"""Session-local inventory and stat cache. No cached fields are written to saves."""

from collections import Counter

from afk_sh import engine as e
from afk_sh import forge, loot

FILTERS = (
    ("Tướng", e.HERO),
    ("Phẩm", e.RARITY),
    ("Ô", e.SLOT),
    ("Điều kiện", ["Mạnh hơn", "Ghép được"]),
)


class Catalog:
    def __init__(self):
        self.filters = [-1] * len(FILTERS)
        self.reset()

    def reset(self):
        self.stamp = None
        self.profiles = {}
        self.better = None
        self.matches = None
        self.sort = None
        self.rates = {}

    def view(self, g):
        # User actions invalidate explicitly. These are the changes possible while AFK.
        stamp = (
            e.farm_stats_key(g),
            g["record"],
            sum(v >= 100 for v in g["codex"].values()),
            g["best"],
            g["difficulty"],
            g["depth"],
            len(g["bag"]),
            bool(g["mission"] and g["mission"][1] > 0),
        )
        if self.stamp != stamp:
            self.reset()
            self.stamp = stamp
        return dict(g, _catalog=self)

    def upgrades(self, g):
        if self.better is None:
            scores = {h: loot.rating(e.profile(g, h)) for h in e.owned(g)}
            self.better = {
                n
                for n, i in enumerate(g["bag"])
                if i[0] in scores
                and e.can_wear(g, i)
                and loot.rating(e.profile(g, i[0], i)) > scores[i[0]] + 1e-9
            }
        return self.better

    def order(self, g):
        if self.matches == tuple(self.filters):
            return self.sort
        up = self.upgrades(g)
        bag = g["bag"]
        counts = Counter(tuple(i[:3]) for i in bag if i[2] < 5 and not forge.protected(i))
        heroes = {h: n for n, h in enumerate(e.owned(g))}
        hero, rarity, slot, criterion = self.filters

        def show(n, i):
            return (
                (hero < 0 or i[0] == hero)
                and (rarity < 0 or i[2] == rarity)
                and (slot < 0 or i[1] == slot)
                and (
                    criterion < 0
                    or (criterion == 0 and n in up)
                    or (criterion == 1 and not forge.protected(i) and counts[tuple(i[:3])] >= 3)
                )
            )

        self.sort = sorted(
            (n for n, i in enumerate(bag) if show(n, i)),
            key=lambda n: (
                n not in up,
                heroes.get(bag[n][0], 99),
                bag[n][0],
                e.ORDER.index(bag[n][1]),
                -bag[n][2],
                -bag[n][4],
            ),
        )
        self.matches = tuple(self.filters)
        return self.sort

    def cycle(self, j, step):
        self.filters[j] = (self.filters[j] + 1 + step) % (len(FILTERS[j][1]) + 1) - 1

    def labels(self):
        return [
            f"{name} · " + (opts[i] if i >= 0 else "Tất cả")
            for i, (name, opts) in zip(self.filters, FILTERS)
        ]

    def panel(self, g, j, h):
        lines = self.labels()
        return [
            f" LỌC KHO · {len(self.order(g))}/{len(g['bag'])} món",
            *[
                (" › " if k == j else "   ") + line
                for k, line in enumerate(lines)
                if h >= 6 or k == j
            ],
            " ↑↓ chọn  ←→ đổi  0 xóa  Enter về",
        ]


def grid(g, slot, r, w, h):
    """One cursor selects a slot and rarity. The owning hero does not matter."""
    own = slot * 10 + r in g["album"]
    first = min(max(0, slot - (h - 4) // 2), max(0, len(e.SLOT) - (h - 3)))
    rows = [f" {e.SHORT[slot]} · {e.RARITY[r]} · " + ("Đã có" if own else "Thiếu")]
    for s in range(first, min(first + h - 3, len(e.SLOT))):
        icons = []
        for k in range(len(e.RARITY)):
            symbol = "◆" if s * 10 + k in g["album"] else "·"
            icons.append("[" + symbol + "]" if k == r and s == slot else " " + symbol + " ")
        rows.append((" › " if s == slot else "   ") + f"{e.SHORT[s]:11}" + "".join(icons))
    rows.append(
        " Nguồn · "
        + (
            "Kho → ghép / thăng phẩm"
            if r == 5
            else "Rương Cổ, Thiên và boss"
            if r >= 3
            else "Mở rương trong Kho"
        )
    )
    rows.append(" ↑↓ ô  ←→ phẩm  Enter tới nguồn  Esc")
    return rows
