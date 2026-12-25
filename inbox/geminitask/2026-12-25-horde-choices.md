---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261225-p930400
key: horde-choices
target: wiki
order: P930400
---

Level-up choice mechanics across Vampire Survivors, Megabonk, Brotato, and Hades rely on distinct rarity weights, Luck scaling formulas, reroll/control economies, and item-combination rules drawn from community wikis and code-analysis pages opened on 2026-12-25.

## 1. Facts Table

| claim | number and unit, or "none" | short proof | URL | date read | primary or secondary source |
| --- | --- | --- | --- | --- | --- |
| VS level-up card count | 3 base, 4 possible cards | "given 3 or 4 unique options consisting of weapons and passive items" | https://vampire-survivors.fandom.com/wiki/Level_up | 2026-12-25 | secondary |
| VS 4th-option Luck formula | 1 - (1 / totalLuck) | "The chance to receive a fourth option is:" | https://vampire-survivors.fandom.com/wiki/Level_up | 2026-12-25 | secondary |
| VS rarity selection formula | itemRarity / itemPoolWeight (sum 2,592 listed) | "selected from the pool at random without repetitions" | https://vampire-survivors.fandom.com/wiki/Level_up | 2026-12-25 | secondary |
| VS owned-item roll formula | 1 + 0.3x - 1/totalLuck (x=2 even, 1 odd) | "performed twice and, if successful, an item already owned" | https://vampire-survivors.fandom.com/wiki/Luck | 2026-12-25 | secondary |
| VS chest tier Luck scaling | levelChance * totalLuck per tier (3->2->1) | "starting from level 3 (5 item chest) proceeding to a lower level" | https://vampire-survivors.fandom.com/wiki/Luck | 2026-12-25 | secondary |
| VS Reroll/Skip/Banish/Seal prices | Reroll 1,000; Skip 100; Banish 100; Seal I-III 10,000 coins init; fee floor(20*1.1^TotalBought) | "Twice per rank, allows you to get different choices when leveling up" | https://vampire-survivors.fandom.com/wiki/PowerUps | 2026-12-25 | secondary |
| VS weapon evolution rule | max base weapon + passive + Treasure Chest | "When a base weapon is leveled to the max and its corresponding" | https://vampire-survivors.fandom.com/wiki/Weapons | 2026-12-25 | secondary |
| Megabonk rarity weights & formula | Common 70, Rare 15, Epic 6, Leg 1.5; S=ln(L/100+1)*1.5 | "base weights Common 70, Rare 15, Epic 6, and Legendary 1.5" | https://megabonk.org/guides/stats/ | 2026-12-25 | secondary |
| Megabonk Luck Tome bonus | +7% Luck/lvl (cap 99; ~0.01% drop unlock) | "Luck Tome currently grants +7% Luck per level" | https://megabonk.org/database/tomes/luck-tome | 2026-12-25 | secondary |
| Megabonk RNG-control unlocks | Refresh 20, Skip 30, Banish 40 quests; Toggler 40 Silver unlocks | "Purchase 40 unlocks (characters, weapons, tomes bought with Silver)" | https://megabonk.org/guides/achievements/collection-secrets | 2026-12-25 | secondary |
| Megabonk pool counts | 30 weapons, 85 items, 23 tomes, 21 characters | "30 Current Weapons 85 Current Items 21 Current Characters" | https://megabonk.org/guides/achievements/collection-secrets | 2026-12-25 | secondary |
| Brotato card counts | 4 upgrades on level up; up to 4 shop items | "offered the choice of 4 different Upgrades" | https://brotato.wiki.spellsandguns.com/Upgrades | 2026-12-25 | secondary |
| Brotato tier minimums & caps | T2 W2 +6%/w max 60%; T3 W4 +2%/w max 25%; T4 W8 +0.23%/w max 8% | "Tier 2 items can appear from Wave/Shop 2+, Tier 3 from Wave/Shop 4+" | https://brotato.wiki.spellsandguns.com/Shop | 2026-12-25 | secondary |
| Brotato tier Luck formula | ((ChancePerWave*(Wave-MinWave-1))+Base)*(100%+Luck), capped | "Odds of each Tier are checked one at a time, starting with Tier-4" | https://brotato.wiki.spellsandguns.com/Shop | 2026-12-25 | secondary |
| Brotato reroll price | floor(0.75*W)+max(1,floor(0.40*W)) materials (1 at W1, 23 at W20) | "First Reroll Price: Rounddown(Wave Number * 0.75) + Reroll Increase" | https://brotato.wiki.spellsandguns.com/Shop | 2026-12-25 | secondary |
| Brotato weapon combine rule | 2 identical same-tier weapons -> 1 next tier (max T4) | "combines the weapon with another weapon of same type and tier" | https://brotato.wiki.spellsandguns.com/Shop | 2026-12-25 | secondary |
| Brotato guaranteed upgrade tiers | L1 T1; L5 T2; L10/15/20 T3; L25+ (every 5th) T4 | "Level 1: 100% Tier 1 Level 5: 100% Tier 2" | https://brotato.wiki.spellsandguns.com/Upgrades | 2026-12-25 | secondary |
| Hades base Boon rarity rolls | Leg/Duo 12%, Epic 5%, Rare 10%, Common 100% (Hermes 1%/3%/6%/100%) | "Roll for a Legendary/Duo Boon. There's a 12% chance that succeeds" | https://www.reddit.com/r/HadesTheGame/comments/llznpb/a_mostly_complete_guide_to_boon_choices_and/ | 2026-12-25 | secondary |
| Hades Mirror rarity & reroll | Olympian +1%/r (40); Pride +1%/r (20); Legacy +1%/r (10); Persuasion 4r (1k-4k) | "Raise your chance for a Boon to be Legendary or Duo" | https://hades.wiki.fextralife.com/Mirror_of_Night | 2026-12-25 | secondary |
| Hades Duo Boons | 28 Duo Boons across 8 Olympians (excl. Hermes, Chaos) | "In Hades there are 28 Duo Boons, shared between 8 different gods" | https://hades.fandom.com/wiki/Duo_Boons | 2026-12-25 | secondary |

## 2. Five Most Surprising Facts

- In Vampire Survivors, owned-item offer odds flip every single level because `x=2` on even levels and `x=1` on odd levels (row 4).
- In Vampire Survivors, the meta PowerUp fee formula `floor(20 * 1.1^TotalBought)` grows exponentially across all PowerUps combined, so fees account for most of the total gold cost (row 6).
- In Hades, standard gods roll Legendary/Duo first at 12% (higher than Epic at 5% and Rare at 10%) when prerequisites are met, while Hermes drops to 1%/3%/6% (row 18).
- In Megabonk, the Luck Tome unlocks via an estimated ~0.01% drop chance from any enemy kill rather than a fixed quest (row 9).
- In Brotato, the shop reroll price formula resets independently for each wave and between level-ups and the shop, though multiple level-ups in one wave share the escalation (row 15).

## 3. What the Sources Disagree About

- Megabonk Luck Tome value: `megabonk.org/database/tomes/luck-tome` states `+7% Luck per level`, whereas `megabonk.org/guides/stats/` lists `Luck Tome: +8% Luck per Tome level`.
- Vampire Survivors total item pool weight: `vampire-survivors.fandom.com/wiki/Level_up` lists weapon pool `1,473` and passive pool `1,250` (sum `2,723`), while stating `(total 2,592)`.
- Hades base Legendary/Duo odds: commenters on `r/HadesTheGame/comments/llznpb` note older player reports claimed `0.35`, whereas the v1.37 Lua inspection reports `0.12`.
- Megabonk formula authority: `megabonk.org/guides/stats/` explicitly notes its rarity weights and logarithmic Luck formula come from community code analysis, not a developer-published equation.

## 4. What Was Looked For and Not Found

- Exact number of distinct items, weapons, or boons a player has seen after ten runs across all four games (tried `https://vampire-survivors.fandom.com/wiki/Level_up`, `https://megabonk.org/guides/achievements/collection-secrets`, `https://brotato.wiki.spellsandguns.com/Shop`, `https://hades.fandom.com/wiki/Duo_Boons`).
- Megabonk level-up card count, per-run coin/silver prices for Refresh/Skip/Banish, and weapon evolution/union rules (tried `https://megabonk.org/guides/stats/`, `https://megabonk.org/guides/achievements/collection-secrets`, and `google:search` queries).
- Exact total item/weapon counts in Vampire Survivors and Brotato from opened pages (tried `https://vampire-survivors.fandom.com/wiki/Weapons` and `https://brotato.wiki.spellsandguns.com/Shop`; `vampire.survivors.wiki` returned no results in search).
- Per-run skip or banish mechanics in Brotato and Hades (not documented on `https://brotato.wiki.spellsandguns.com/Shop`, `https://brotato.wiki.spellsandguns.com/Upgrades`, or `https://hades.wiki.fextralife.com/Mirror_of_Night`).
