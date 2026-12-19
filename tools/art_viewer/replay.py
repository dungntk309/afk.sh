"""Bake practice fights and reuse the web game's battle drawing code."""
from afk_sh import engine as e, studio
from docs.play.bridge import battle


def replays(bosses):
    groups = [[0, 1, 2], [4, 5, 3], [6, 7, 8], [9, 1, 3]]
    for k, name in enumerate([*e.MONSTER, *bosses]):
        boss = k >= 10
        zone = k % 10
        stage = zone * 10 + (10 if boss else 6)
        party = groups[k % len(groups)]
        level = 1 + zone * 10
        g = e.new()
        g.update(team=party, owned=list(range(10)), level=[level] * 10)
        practice = studio.Practice(g)
        practice.skills = ["a0", "a2", "a4"]
        units = practice.team()
        # Match practice stats to the wave so later zones also show skill casts.
        variant = (4 - stage) % 6
        base = e.arena.fight(units, stage, boss, variant)
        ratio = sum(base["frames"][0][2]) / sum(u.atk for u in units)
        candidates = []
        for target in (12, 18, 24, 9, 6, 4):
            team = tuple(u._replace(atk=max(1, round(u.atk * ratio / target)),
                                    hp=round(u.hp * max(1, ratio / 5))) for u in units)
            fight = e.arena.fight(team, stage, boss, variant)
            candidates.append(fight)
        best = min(candidates, key=lambda f: (not f["win"], abs(f["duration"] - 9)))
        yield dict(battle(best), zone=zone, stage=stage, zoneName=e.ZONE[zone],
                   boss=boss, label=name, monster=k, level=level, name=name)


def renderer(source):
    # Only include the canvas compositor. No save, worker or cloud access.
    def block(start, stop):
        a = source.index(start)
        return source[a:source.index(stop, a)]

    return """
    window.renderReplay = (() => {
    const $ = s => document.querySelector(s), low = false
    const environment = $('#world'), creatures = $('#creatures')
    """ + block("const field = Object.assign", "function draw(t,") + """
    return function(trial, t, heroes) {
      const v = {heroes: heroes.map((name,id)=>({id,name,level:trial.level}))}
      const f = trial, time = Math.min(t / 1000, f.duration)
    """ + block("  const zone = trial ?", "  if ($('#pet')") + """
    }
    })()
    """
