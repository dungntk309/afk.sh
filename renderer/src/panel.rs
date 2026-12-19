//! Mobile menus. Browser code handles focus, device-specific number formatting and canvas elements.
use serde_json::Value;
use std::fmt::Display;
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn n(v: &Value) -> i64 {
    v.as_i64().unwrap_or_default()
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn esc(text: impl Display) -> String {
    text.to_string()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn button(label: impl Display, action: impl Display, class: &str, disabled: bool) -> String {
    format!(
        r#"<button class="{}" data-do="{}" {}>{}</button>"#,
        class,
        esc(action),
        if disabled { "disabled" } else { "" },
        esc(label)
    )
}
fn btn(label: impl Display, action: impl Display) -> String {
    button(label, action, "", false)
}
fn gold(label: impl Display, action: impl Display) -> String {
    button(label, action, "gold", false)
}
fn row(items: impl IntoIterator<Item = String>) -> String {
    format!(
        r#"<div class="row">{}</div>"#,
        items.into_iter().collect::<String>()
    )
}
fn desc(text: impl Display) -> String {
    format!("<p>{}</p>", esc(text))
}
fn title(text: impl Display) -> String {
    format!("<h3>{}</h3>", esc(text))
}
fn clean(text: &str) -> String {
    text.replace("Enter", "Chạm")
        .replace("← →", "‹ ›")
        .replace("  ", " ")
}
fn entries(v: &Value, challenge: bool) -> String {
    const CHALLENGES: [&str; 12] = [
        "tower",
        "daily",
        "dungeon",
        "trip",
        "world",
        "vault",
        "ruins",
        "mirror",
        "rush",
        "apex",
        "loss",
        "difficulty",
    ];
    list(&v["pages"])
        .iter()
        .filter(|a| CHALLENGES.contains(&s(&a[0])) == challenge)
        .map(|a| {
            let open = a[2] == true;
            let mut label = if a[4] == true {
                "✦ ".to_string()
            } else {
                String::new()
            };
            label += s(&a[1]);
            if !open {
                if n(&a[3]) > 0 {
                    label += &format!(" · Qua ải {}", a[3])
                } else {
                    label += " · Chưa mở"
                }
            }
            button(label, format!("go {}", s(&a[0])), "list", !open)
        })
        .collect()
}
fn cloud(state: &Value) -> String {
    let mut out = title(s(&state["status"]));
    if state["linked"] == true {
        if state["conflict"] == true {
            out +=
                &desc("Hai máy đã cùng thay đổi đội. Tải bản trên máy trước khi chọn bản cloud.");
            out += &gold("Dùng bản cloud", "remote");
        } else {
            out += &btn("Đồng bộ ngay", "sync")
        }
        out += &btn("Ngắt liên kết, giữ đội trên máy", "local")
    } else {
        out+=&desc("Chạy afk cloud pair trên máy đã liên kết rồi dán liên kết một lần. Chỉ dùng mã của chính bạn.");
        out +=
            r#"<textarea id="pair" placeholder="Liên kết ghép đội" autocomplete="off"></textarea>"#;
        out += &gold("Ghép đội", "pair");
    }
    out += &btn("Tải save hiện tại", "export");
    if state["backup"] == true {
        out += &btn("Tải bản trước khi đổi đội", "backup")
    }
    out+&title("Cài trên điện thoại")+&desc("Safari · Chia sẻ → Thêm vào MH chính.\nChrome · Menu → Cài đặt ứng dụng.\nNên cài trước khi ghép đội vì trình duyệt và ứng dụng có thể lưu riêng.")
}
pub fn render(input: &Value) -> String {
    let v = &input["v"];
    let page = s(&input["page"]);
    let idx = n(&input["idx"]);
    let hero = &input["hero"];
    let heroes = list(&v["heroes"]);
    let find = |id: &Value| heroes.iter().find(|a| a["id"] == *id);
    let h = find(hero).unwrap_or(&v["heroes"][0]);
    let choose = || {
        row([
            btn("‹", "shift -1"),
            button(
                format!("{} · {}", s(&h["name"]), h["level"]),
                "go heroes",
                "lit",
                false,
            ),
            btn("›", "shift 1"),
        ])
    };
    let mut out = String::new();
    match page {
        "heroes" => {
            out += &choose();
            out += r#"<canvas id="portrait" width="192" height="144" aria-label="Xem đòn đánh"></canvas>"#;
            let a = &input["numbers"];
            out += &row([
                desc(format!("Công {}  ·  HP {}", s(&a[0]), s(&a[1]))),
                desc(format!("Lv.{}", h["level"])),
            ]);
            out += &desc(format!("Lên cấp cần {} vàng và {} EXP", s(&a[2]), s(&a[3])));
            out += &row([gold("Nâng cấp", "up"), btn("Tối đa", "up 1")]);
            out += &row([btn("Kỹ năng", "go skill"), btn("Đột phá", "go ascend")]);
            out += &row([btn("Tủ đồ", "go wardrobe"), btn("Luyện tập", "go training")]);
            out += &title("Chọn vị trí trong đội");
            out += &row(list(&v["team"]).iter().enumerate().map(|(i, id)| {
                let name = find(id).map_or("Trống", |a| s(&a["name"]));
                button(
                    format!("{} · {name}", i + 1),
                    format!("swap {i}"),
                    if id == hero { "lit" } else { "" },
                    false,
                )
            }));
            out += &title("Đang mặc");
            if list(&v["gear"]).is_empty() {
                out += &desc("Mở rương trong Túi đồ để nhận trang bị.")
            }
            for a in list(&v["gear"]) {
                out += &button(s(&a[1]), format!("item {}", a[0]), "list", false)
            }
            out += &btn("Mở tướng", "go quest");
        }
        "training" => {
            out += &choose();
            out += &desc("Đấu thử một mình với boss. Không tốn chìa, không nhận thưởng.");
            out += r#"<select id="move" aria-label="Chiêu"><option value="0">Chiêu đang dùng</option>"#;
            for (i, m) in list(&v["moves"]).iter().enumerate() {
                out += &format!(r#"<option value="{}">{}</option>"#, i + 1, esc(s(m)))
            }
            out += r#"</select><select id="element" aria-label="Hệ"><option value="0">Hệ gốc</option><option value="1">Lửa</option><option value="2">Băng</option><option value="3">Sét</option></select>"#;
            out += &format!(
                r#"<label>Ải <input id="level" type="number" min="1" max="100" value="{}"></label>"#,
                n(&v["frontier"])
            );
            out += &gold("Đấu thử", "trial");
        }
        "bag" => {
            let boxes = n(&v["boxes"]);
            let start = n(&input["start"]);
            let size = n(&v["size"]);
            out += &title(format!("{boxes} rương · {} bụi", v["dust"]));
            let amount = if boxes > 0 { boxes.min(10) } else { 10 };
            out += &row([
                button("Mở 1", "open 1", "", boxes == 0),
                button(format!("Mở {amount}"), "open 10", "gold", boxes == 0),
            ]);
            out += &btn("Mặc đồ tốt nhất", "best");
            out += &title(format!("Trang bị · {size}"));
            for a in list(&v["bag"]) {
                let (prefix, class) = if a[2] == true {
                    ("↑ ", "list lit")
                } else {
                    ("", "list")
                };
                out += &button(
                    format!("{prefix}{}", s(&a[1])),
                    format!("item {}", a[0]),
                    class,
                    false,
                )
            }
            if start > 0 || size > 20 {
                out += &row([
                    button("Trước", "slice -20", "", start == 0),
                    button("Sau", "slice 20", "", start + 20 >= size),
                ])
            }
        }
        "item" => {
            out += &title(s(&v["item"]));
            out += &desc(
                list(&v["info"])
                    .iter()
                    .map(s)
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            if !s(&v["old"]).is_empty() {
                out += &desc(format!("Đang mặc · {}", s(&v["old"])))
            }
            if idx >= 0 {
                out += &gold("Trang bị", "equip")
            }
            out += &title(format!("Xưởng · {} bụi", v["dust"]));
            for (i, t) in list(&v["options"]).iter().enumerate() {
                out += &button(s(t), format!("forge {i}"), "list", false)
            }
        }
        "activities" => {
            out = button("Phòng luyện tập", "go training", "lit", false) + &entries(v, true)
        }
        "menu" => {
            out += &row([btn("Cloud", "go cloud"), btn("Nhật ký", "go journal")]);
            out += &btn(
                if input["low"] == true {
                    "Tiết kiệm pin · Bật"
                } else {
                    "Tiết kiệm pin · Tắt"
                },
                "low",
            );
            out += &title("Đội hình & hoạt động");
            out += &entries(v, false);
            let status = if input["offline"] == true {
                "Sẵn sàng chơi offline"
            } else {
                "Chưa xác nhận bộ nhớ offline"
            };
            out += &desc(format!("AFK.sh Mobile 1.0 · {status}"))
        }
        "journal" => {
            for t in list(&v["log"]).iter().rev() {
                out += &desc(s(t))
            }
            if out.is_empty() {
                out = desc("Chưa có sự kiện")
            }
        }
        "cloud" => return cloud(&input["state"]),
        _ => {
            let panel = &v["panel"];
            if !panel.is_array() {
                return desc("Chưa mở hoạt động này.");
            }
            let options = list(&panel[1]);
            if matches!(page, "skill" | "wardrobe" | "shop" | "trip" | "orders")
                && !(page == "trip" && !v["runner"][1].is_null())
            {
                out += &choose()
            }
            out += &title(s(&panel[0]));
            if page == "trip" && v["runner"].is_array() {
                out += r#"<canvas id="trail" width="128" height="40" style="width:100%;image-rendering:pixelated"></canvas>"#
            }
            if matches!(page, "stars" | "ascend") && !s(&v["omni"]).is_empty() {
                out += &gold(s(&v["omni"]), "omni");
                out += &desc("Chỉ bù phần thiếu khi đột phá hoặc trùng sinh.")
            }
            if page == "dungeon" {
                out += &row([
                    btn("Hầm Rune", "dungeon 0"),
                    btn("Đền Huy hiệu", "dungeon 1"),
                ])
            }
            if page == "tower" || (page == "dungeon" && v["canClimb"] == true) {
                out += &gold(
                    if page == "dungeon" {
                        "Tự đánh liên tiếp · dùng vé"
                    } else {
                        "Tự đánh liên tiếp · thế đầu tiên"
                    },
                    "climb",
                )
            }
            if page == "skill" && v["detail"].is_array() {
                let detail = list(&v["detail"])
                    .iter()
                    .map(s)
                    .collect::<Vec<_>>()
                    .join("\n");
                out += &desc(
                    detail
                        .replace("Enter", "Nâng cấp")
                        .replace("• L để", "• Chạm Lắp / tháo để")
                        .replace("Bấm 1–4 để xem. ", ""),
                );
                out += &row([
                    gold("Học / nâng", format!("act {idx}")),
                    btn("Lắp / tháo", "place"),
                ]);
                for (i, mods) in list(&v["mods"]).iter().enumerate() {
                    out += &title(format!("Nhánh {}", i + 1));
                    for (k, m) in list(mods).iter().enumerate() {
                        out += &button(
                            format!("{} · {}", s(&m["name"]), s(&m["desc"])),
                            format!("branch {i} {k}"),
                            "list",
                            false,
                        )
                    }
                }
                return out + &btn("Danh sách kỹ năng", "skill -1");
            }
            if matches!(page, "wardrobe" | "pets") {
                let skin = page == "wardrobe";
                out += if skin {
                    r#"<canvas id="look" width="92" height="96"></canvas>"#
                } else {
                    r#"<canvas id="pet" width="96" height="96"></canvas>"#
                };
                if idx >= 0 {
                    out += &row([
                        gold(
                            if skin {
                                "Mặc cả bộ"
                            } else {
                                "Chọn / nâng"
                            },
                            format!("act {idx}"),
                        ),
                        if skin {
                            btn("Chỉ đổi dáng", "look")
                        } else {
                            String::new()
                        },
                    ])
                }
                out += &desc("Chạm vào tên để xem thử");
                for (i, o) in options.iter().enumerate() {
                    out += &button(
                        s(o),
                        format!("skill {i}"),
                        if i as i64 == idx { "list lit" } else { "list" },
                        false,
                    )
                }
                return out;
            }
            if page != "skill" {
                let lines = list(&panel[2])
                    .iter()
                    .map(s)
                    .filter(|t| !t.is_empty())
                    .map(|t| format!("• {}", clean(t)))
                    .collect::<Vec<_>>();
                out += &desc(lines.join("\n"))
            }
            for (i, t) in options.iter().enumerate() {
                let text = clean(s(t));
                out += &match page {
                    "stars" if i < list(&v["canStar"]).len() => {
                        button(s(t), format!("act {i}"), "list", v["canStar"][i] != true)
                    }
                    "dungeon" if v["cursor"] == i && v["canClimb"] == true => button(
                        format!("Đi tiếp · {text}"),
                        format!("act {i}"),
                        "list lit",
                        false,
                    ),
                    "skill" if i as i64 > n(&v["skills"]) => {
                        btn(format!("Hoàn điểm · {} bụi", v["refund"]), "refund")
                    }
                    "album" | "codex" | "report" => desc(s(t)),
                    "skill" if (i as i64) < n(&v["skills"]) => {
                        button(text, format!("skill {i}"), "list", false)
                    }
                    _ => button(text, format!("act {i}"), "list", false),
                }
            }
        }
    }
    out
}

/// Render the persistent controls together with the current menu. Only the
/// text of the stage and title is assigned via textContent by the DOM host.
pub fn screen(input: &Value) -> String {
    const TABS: [(&str, &str, &str); 5] = [
        (
            "home",
            "Chiến đấu",
            "M3 3l5 1 13 16m0-17-5 1L3 20M3 14l6 7m12-7-6 7",
        ),
        (
            "heroes",
            "Tướng",
            "M4 20v-9a8 8 0 0 1 16 0v9l-5 1v-8l5-3H4l5 3v8zM12 3v7",
        ),
        (
            "bag",
            "Túi đồ",
            "M5 21h14l1-11-4-4H8l-4 4zM9 6V3h6v3M5 13h14m-7 0v3",
        ),
        (
            "activities",
            "Phó bản",
            "M3 21V4h4v4h3V4h4v4h3V4h4v17h-6v-5a3 3 0 0 0-6 0v5z",
        ),
        ("menu", "Menu", "M3 5h18M3 12h18M3 19h18"),
    ];
    let v = &input["v"];
    let page = s(&input["page"]);
    let nav:String=TABS.iter().map(|(key,name,path)|{
        let class=if input["active"]==*key{"lit"}else{""};
        format!(r#"<button data-do="tab {key}" class="{class}"><svg viewBox="0 0 24 24" stroke="currentColor" stroke-width="2" fill="none" stroke-linejoin="round"><path d="{path}"/></svg>{name}</button>"#)
    }).collect();
    let title = match page {
        "cloud" => "Đồng bộ & lưu game",
        "item" => "Trang bị",
        "journal" => "Nhật ký",
        "training" => "Phòng luyện tập",
        _ => TABS
            .iter()
            .find(|a| a.0 == page)
            .map(|a| a.1)
            .or_else(|| {
                list(&v["pages"])
                    .iter()
                    .find(|p| p[0] == page)
                    .map(|p| s(&p[1]))
            })
            .unwrap_or(""),
    };
    let num = |i: usize| esc(s(&input["wallet"][i]));
    let wallet = format!(
        "<b>◉ {} G</b><span>✦ {} EXP</span><span>◆ {} xu</span>",
        num(0),
        num(1),
        num(2)
    );
    let auto = input["autoClimb"] == true;
    let climb = &input["climb"];
    let replay = input["replay"] == true;
    let stage = if replay {
        s(&input["label"]).to_string()
    } else {
        format!(
            "ẢI {} / 100  ·  {}{}",
            v["stage"],
            if v["boss"] == true { "BOSS " } else { "" },
            s(&v["foe"]).to_uppercase()
        )
    };
    let fight = if replay {
        let mut buttons =
            btn(format!("Tốc độ ×{}", input["speed"]), "speed") + &btn("Kết thúc", "skip");
        if auto {
            buttons += &btn("Dừng tự đánh", "stopClimb")
        }
        buttons
    } else if climb.is_object() {
        gold(format!("Đi tiếp · {}", climb["floor"]), "nextFloor")
            + &btn(
                if auto {
                    "Dừng tự đánh"
                } else {
                    "Tự đánh"
                },
                "toggleClimb",
            )
            + &btn("Về", format!("go {}", s(&climb["page"])))
    } else {
        let pinned = n(&v["pin"]);
        let on = v["auto"] == true;
        btn(
            if pinned > 0 {
                format!("Ải {pinned}")
            } else {
                "Chọn ải".into()
            },
            "go stage",
        ) + &button(
            if on { "Auto ●" } else { "Auto ○" },
            "auto",
            if on { "lit" } else { "" },
            false,
        ) + &gold(format!("Boss · {} chìa", v["keys"]), "boss")
    };
    let mut home = format!(
        r#"<div class="between"><b>Đội hình</b><small>{} quái đã hạ</small></div>"#,
        num(3)
    );
    home+=&row(list(&v["party"]).iter().enumerate().map(|(i,id)|{
        if let Some(h)=list(&v["heroes"]).iter().find(|h|h["id"]==*id){
            format!(r#"<button class="hero" data-do="hero {}"><canvas width="60" height="64"></canvas>{}<small>Lv.{}</small><progress id="hp{i}" max="1"></progress><progress id="mp{i}" class="mp" max="100"></progress></button>"#,n(id),esc(s(&h["name"])),n(&h["level"]))
        }else{button("＋ Mở tướng","go quest","hero",false)}
    }));
    let seconds = v["seconds"].as_f64().unwrap_or_default() as u64;
    let clock = format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    );
    let pending = n(&v["pending"]);
    let reward = if pending > 0 {
        gold("Nhận ngay", "claim")
    } else {
        gold("Mở kho", "tab bag")
    };
    home += &format!(
        r#"<div class="reward"><div><b>▣ Rương AFK · {pending}</b><br><small>{clock} · {} trong kho</small></div>{reward}</div>"#,
        n(&v["boxes"])
    );
    for (name, key) in [
        ("Thành tựu mở tướng", "quest"),
        ("Nhiệm vụ ngày", "tasks"),
        ("Nhiệm vụ tuần", "weekly"),
    ] {
        home += &button(format!("{name}   ›"), format!("go {key}"), "between", false)
    }
    let html = if page == "home" {
        String::new()
    } else {
        render(input)
    };
    serde_json::json!({"nav":nav,"wallet":wallet,"stage":stage,"fight":fight,"home":home,"title":title,"html":html}).to_string()
}
