"""Describe Iris shots without inferring a cast from the last reaction label."""
from afk_sh import kits


def event(fight, index, frame):
    owner = frame.actor
    if not 0 <= owner < 3 or fight["team"][owner].hero != 1:
        return None
    arrows = [j for j, amount, _ in frame.hits if j >= 3 and amount <= 0]
    if not arrows:
        return None
    skills = kits.kit_of(1)["actives"]
    name = fight.get("casts", {}).get(index, (frame.skill,))[0].removesuffix(" ✦")
    variant = next((i for i, skill in enumerate(skills) if skill["name"] == name), -1)
    act = next((a for a in fight["team"][owner].acts if a[0] == name), None)
    fx = dict(act[6]) if act else {}
    element = 0
    if "burn" in fx:
        element = 1
    elif "freeze" in fx:
        element = 2
    elif fx.get("stun", 0) > (4 if variant == 5 else 0):
        element = 3
    return dict(
        actor=owner, at=frame.at, target=arrows[0], arrows=arrows,
        landed=sorted({j for j, amount, _ in frame.hits if j >= 3 and amount < 0}),
        skill=name if variant >= 0 else "", variant=max(0, variant), element=element,
        dot=frame.skill in ("Cháy", "Độc", "Chảy máu"),
        flags=[(tag[5:], j) for tag, src, j in frame.triggers if src == owner and tag.startswith("iris-")],
    )
