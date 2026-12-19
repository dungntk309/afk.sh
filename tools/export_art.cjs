// Ahead-of-time translation of the shared drawing functions. Node and acorn
// are needed only when refreshing art. No source parser ships in the renderer.
const fs = require('node:fs')
const {parse} = require(require.resolve('acorn', {paths: [__dirname + '/../mobile']}))
process.chdir(require('node:path').resolve(__dirname, '..'))
const q = JSON.stringify
const out = []
const files = ['renderer/src/canvas.js','afk_sh/iris.js','afk_sh/casters.js','afk_sh/bram.js','mobile/src/chibi.js','afk_sh/arena-art.js','afk_sh/cast.js','afk_sh/bram-hd.js','renderer/src/effects.js','renderer/src/hud.js','afk_sh/dots.cjs','renderer/src/scene.js']
let serial=0
function key(n) {return n.computed ? expr(n.property)+'.text()' : q(n.property.name)+'.to_owned()'}
function vector(ns) {
  if (!ns.some(n=>n?.type==='SpreadElement')) return 'vec!['+ns.map(expr).join(',')+']'
  return '{let mut list=Vec::new();'+ns.map(n=>n.type==='SpreadElement'?'list.extend('+expr(n.argument)+'.items());':'list.push('+expr(n)+');').join('')+'list}'
}
function bind(n,x,declare=true) {
  if(!n)return ''
  switch(n.type){
    case 'Identifier':return 'a.'+(declare?'def':'set')+'(s,'+q(n.name)+','+x+');'
    case 'MemberExpression':return expr(n.object)+'.put('+key(n)+','+x+');'
    case 'AssignmentPattern':return bind(n.left,x+'.otherwise(||'+expr(n.right)+')',declare)
    case 'ArrayPattern':return '{let tmp='+x+';'+n.elements.map((v,i)=>bind(v,'tmp.at('+i+')',declare)).join('')+'}'
    case 'ObjectPattern':return '{let tmp='+x+';'+n.properties.map(p=>bind(p.value,'tmp.get('+q(p.key.name)+')',declare)).join('')+'}'
    default:throw Error(n.type)
  }
}
function fun(n,name='draw') {
  const id='art_'+serial+++'_'+name.replace(/\W/g,'_')
  const args=n.params.map((p,i)=>p.type==='RestElement'?bind(p.argument,'arr(args.iter().skip('+i+').cloned().collect())'):bind(p,'arg(&args,'+i+')')).join('')
  const body=n.body.type==='BlockStatement'?block(n.body.body)+'U':expr(n.body)
  out.push('fn '+id+'(a:&Art,parent:usize,this:V,args:Vec<V>)->V{let s=a.scope(parent);'+args+body+'}\n')
  return 'F(s,'+id+')'
}
function expr(n) {
  if(!n)return 'U'
  const e=expr
  switch(n.type) {
    case 'Identifier':return 'a.var(s,'+q(n.name)+')'
    case 'Literal':return n.regex?'U':n.value===null?'Null':typeof n.value==='number'?'N('+n.value+'f64)':typeof n.value==='boolean'?'B('+n.value+')':'st('+q(n.value)+')'
    case 'ThisExpression':return 'this.clone()'
    case 'ChainExpression':return e(n.expression)
    case 'MemberExpression':return e(n.object)+'.get(&'+key(n)+')'
    case 'ArrayExpression':return 'arr('+vector(n.elements)+')'
    case 'ObjectExpression':return '{let obj=object();'+n.properties.map(p=>p.type==='SpreadElement'?'obj.copy(&'+e(p.argument)+');':'obj.put('+(p.computed?e(p.key)+'.text()':q(String(p.key.name??p.key.value))+'.into()')+','+e(p.value)+');').join('')+'obj}'
    case 'ArrowFunctionExpression':case 'FunctionExpression':return fun(n)
    case 'CallExpression':case 'NewExpression':{
      let c=n.callee,v=vector(n.arguments)
      if(c.optional)return '{let receiver='+e(c.object)+';if receiver.empty(){U}else{receiver.method(a,&'+key(c)+','+v+')}}'
      if(c.type==='MemberExpression')return e(c.object)+'.method(a,&'+key(c)+','+v+')'
      return e(c)+'.call(a,U,'+v+')'
    }
    case 'BinaryExpression':return e(n.left)+'.op('+q(n.operator)+','+e(n.right)+')'
    case 'LogicalExpression':return '{let l='+e(n.left)+';if '+({'||':'l.yes()','&&':'!l.yes()','??':'!l.empty()'}[n.operator])+'{l}else{'+e(n.right)+'}}'
    case 'ConditionalExpression':return '(if '+e(n.test)+'.yes(){'+e(n.consequent)+'}else{'+e(n.alternate)+'})'
    case 'UnaryExpression':return e(n.argument)+'.unary('+q(n.operator)+')'
    case 'SequenceExpression':return '{'+n.expressions.map(e).join(';')+'}'
    case 'AssignmentExpression':{
      const x=n.operator==='='?e(n.right):e(n.left)+'.op('+q(n.operator[0])+','+e(n.right)+')'
      return '{let rhs='+x+';'+bind(n.left,'rhs.clone()',false)+'rhs}'
    }
    case 'UpdateExpression':return '{let prev='+e(n.argument)+';let next=N(prev.num()'+(n.operator==='++'?'+':'-')+'1.);'+bind(n.argument,'next.clone()',false)+(n.prefix?'next':'prev')+'}'
    default:throw Error(n.type)
  }
}
function block(ns){return [...ns.filter(n=>n.type==='FunctionDeclaration'),...ns.filter(n=>n.type!=='FunctionDeclaration')].map(n=>stmt(n)).join('\n')}
function stmt(n) {
  if(!n)return ''
  switch(n.type){
    case 'ClassDeclaration':return 'a.def(s,'+q(n.id.name)+',Class('+q(n.id.name)+'));'+n.body.body.map(m=>'a.def(s,'+q(n.id.name+'.'+m.key.name)+','+fun(m.value,m.key.name)+');').join('')
    case 'FunctionDeclaration':return bind(n.id,fun(n,n.id.name))
    case 'VariableDeclaration':return n.declarations.map(d=>bind(d.id,expr(d.init))).join('')
    case 'ExpressionStatement':return 'let _='+expr(n.expression)+';'
    case 'BlockStatement':return '{let s=a.scope(s);'+block(n.body)+'}'
    case 'ReturnStatement':return 'return '+expr(n.argument)+';'
    case 'IfStatement':return 'if '+expr(n.test)+'.yes(){'+stmt(n.consequent)+'}else{'+stmt(n.alternate)+'}'
    case 'ForOfStatement':return 'for item in '+expr(n.right)+'.items(){let s=a.scope(s);'+bind(n.left.declarations[0].id,'item')+stmt(n.body)+'}'
    case 'ForStatement':return '{let s=a.scope(s);'+stmt(n.init)+'let mut first=true;loop{if !first{let _='+expr(n.update)+';}first=false;if !'+expr(n.test)+'.yes(){break;}'+stmt(n.body)+'}}'
    case 'WhileStatement':return 'while '+expr(n.test)+'.yes(){'+stmt(n.body)+'}'
    case 'SwitchStatement':return 'match '+expr(n.discriminant)+'.num() as i32{'+n.cases.map(c=>(c.test?c.test.value:'_')+'=>{'+block(c.consequent.filter(x=>x.type!=='BreakStatement'))+'},').join('')+(n.cases.some(c=>!c.test)?'':'_=>{}')+'}'
    case 'ContinueStatement':return 'continue;'
    case 'EmptyStatement':return ''
    default:throw Error(n.type)
  }
}
const init=files.map(file=>{
  const src=fs.readFileSync(file,'utf8').split('async function run()')[0]
  const ast=parse(src,{ecmaVersion:2024})
  return '// '+file+'\n'+block(ast.body.filter(n=>!n.expression?.right?.async))
})
const code='// Generated by tools/export_art.cjs. Edit shared art sources instead.\n#![allow(unused,non_snake_case,clippy::all)]\nuse super::*;\n'+out.join('')+'pub(super) fn init(a:&Art){let s=0;\n'+init.join('\n')+'}\n'
const path='renderer/src/art/generated.rs'
if(process.argv.includes('--check')) {if(fs.readFileSync(path,'utf8')!==code)throw Error('Run node tools/export_art.cjs')}
else fs.writeFileSync(path,code)
