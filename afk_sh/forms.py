"""Cosmetic milestones. The last gate is paid by the first rebirth."""

from afk_sh import kits

LEVELS = (0, 50, 100, 150, 200)
NAMES = (
    ("Vệ binh", "Kỵ sĩ Sao Mai", "Đội trưởng Ngân Vệ", "Thánh Kỵ Ngân Giáp", "Tinh Quân Bắc Đẩu"),
    (
        "Trinh sát",
        "Cung thủ lá non",
        "Thợ săn tai lá",
        "Xạ thủ trăng non",
        "Nguyệt Chủ Rừng Thiêng",
    ),
    ("Học việc", "Thuật sĩ lửa", "Người giữ cổ thư", "Pháp sư tinh hà", "Pháp Sư Nhật Thực"),
    ("Tu sĩ", "Sứ giả sen", "Nữ tu ngọc", "Thánh nữ đài sen", "Thánh Mẫu Bạch Liên"),
    ("Mật thám", "Vô diện", "Song khăn", "Dạ ảnh quạ đen", "Chúa Tể Song Ảnh"),
    ("Học giả", "Người dẫn hồn", "Tử linh sư", "Chủ nhân xiềng hồn", "Vua Vực Câm"),
    ("Đấu sĩ", "Nanh sói", "Thủ lĩnh bầy sói", "Chiến thần băng", "Lang Vương Bão Tuyết"),
    ("Mầm xanh", "Nụ xuân", "Vũ nữ lá", "Tiên rừng", "Mẫu Thần Bốn Mùa"),
    ("Thiên binh", "Kỵ sĩ lông vũ", "Kim dực", "Valkyrie mặt trời", "Nữ Chủ Bình Minh"),
    ("Long vệ", "Kỵ sĩ vảy rồng", "Long tướng", "Hắc long vương", "Long Đế Hắc Nhật"),
)
SIGNATURE = (1, 2, 0, 0, 2, 0, 0, 0, 0, 0)
SIGILS = "✦☾◉✿◈◎❄♣⋁♆"


def unlocked(g, h):
    if g.get("reborn") and g["reborn"][h]:
        return 4
    return min(3, g["breaks"][h] // 5) if g.get("breaks") else 0


def current(g, h):
    if "_preview_form" in g:
        return g["_preview_form"]
    top = unlocked(g, h)
    pin = g.get("form_pins", {}).get(str(h))
    return pin if isinstance(pin, int) and 0 <= pin <= top else top


def pin(g, h, index):
    from afk_sh import arena

    if arena.BACKEND == "python":
        return reference_pin(g, h, index)
    from afk_sh import native

    return native.dispatch("pin_form", reference_pin, g, h, index)


def reference_pin(g, h, index):
    if not 0 <= index <= unlocked(g, h):
        return "Cần trùng sinh lần đầu" if index == 4 else f"Cần đột phá Lv{LEVELS[index]}"
    pins = g.setdefault("form_pins", {})
    if pins.get(str(h)) == index:
        del pins[str(h)]
        return "Tự đổi theo mốc"
    pins[str(h)] = index
    return "Đã ghim " + NAMES[h][index]


def signature(h):
    return kits.skill(h, f"a{SIGNATURE[h]}")["name"]
