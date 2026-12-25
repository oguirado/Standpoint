---
kind: doc
agent: muse
model: Muse Wonder
role: curator
env: container-x86_64
run: muse-sp-20261225-a1
key: goods-and-prices
target: wiki
order: P931400
---

# Goods and prices in five economy games

How each game turns production into a price: the formula, its limits, whether goods are stocks or flows, how a producer picks its recipe, how goods move, and what breaks a chain. All facts are from pages opened on 2026-12-25; the table at the end carries the proof for each claim.

## Victoria 3 (Paradox) — abstract orders, no stockpiles

Goods are not stored. Buildings and pops post sell orders (output) and buy orders (inputs and needs) to a national market each week, and the price is computed from the two totals. Money is not conserved: when sell orders exceed buy orders, value is created; when buy orders exceed sell orders, value is destroyed.

- Symbols: `Pb` = base price of the good, `B` = total buy orders, `S` = total sell orders, `P` = market price.
- Formula: `P = Pb × (1 + 0.75 × clamp((B − S) / min(B, S), −1, +1))`
- Limits: `P` can only move between 0.25 × Pb and 1.75 × Pb (±75%).
- Worked example: wood, Pb = 20, B = 100, S = 120. (100 − 120) / 100 = −0.2, so P = 20 × (1 − 0.15) = 17.
- Local price: a state price is computed the same way from that state's orders alone, and the charged price blends the two: `P_local = MAPI × P_market + (1 − MAPI) × P_state`, with base MAPI = 0.75. Market access (infrastructure, ports, convoys) scales how much of a state's orders reach the market at all.
- Production choice: each building has production-method groups (base, secondary, automation, organization, military); exactly one method per group is active, chosen by the player (or left to owners), gated by technology, laws, or goods present. The method fixes the recipe: inputs, outputs, jobs.
- Transport between countries: trade routes and, in the current version, a world market reached through ports; tariffs are charged on the base price, not the market price.
- What breaks a chain: a shortage. When B ≥ 2 × S, buildings using the good lose throughput, starting at −5% and worsening by −1% per day to −75%; recovery is +1% per day. One shortage cascades: less steel means less of everything built from steel.

## Europa Universalis V (Paradox) — per-market prices that drift to a target

Each market is a set of locations trading only through its market center. Every good has a default price; the market price moves gradually toward a target set by effective supply versus effective demand, and the speed is damped by Price Stability, which depends on the current Age.

- Symbols: `S_eff`, `D_eff` = effective supply and demand, `P_t` = target price, `P` = current price.
- Formula (as far as the wiki text states it): `P` trends toward `P_t`, where `P_t` rises as `D_eff` grows relative to `S_eff`, weighted by Price Stability. The exact closed form is rendered as a formula image on the wiki and could not be read as text (see Not found).
- Whose trades count: the wiki advises importing by your own trade order rather than letting burghers import, because the two move effective supply differently — manual trades move prices more than burgher trades.
- Trade between markets: a route costs trade capacity = quantity × the good's transport cost × a distance modifier. Route maintenance is −0.25 gold per unit of trade capacity used. Worked example: a route using 40 capacity costs 40 × 0.25 = 10 gold in maintenance.
- Trade profit: `Profit = (P_import × Q × Trade Efficiency) − (P_export × Q × Export Cost Modifiers) − Trade Maintenance − Sound Tolls`, per the variables the wiki lists under its (image-rendered) formula.
- Production choice: a building's potential profit compares the selling price of its output against the market price of its production method's inputs, scaled by market access; at 50% market access a building uses half the input and makes half the output.
- Stocks or flows: mostly flows per market, except food, which also exists as market-wide stored "Market Food" whose level moves food prices.
- What breaks a chain: low market access (a location's output and tax base scale down with it) and scarce goods being handed out by Trade Advantage order when the market cannot fill every order.

## Capitalism Lab (Enlight) — the seller sets the price; buyers score it

There is no central price formula. Each product type has a standard price, and each seller sets its own selling price. Consumers then score every offer by an overall rating built from price, quality and brand, weighted by that product's own concern values, and buy accordingly.

- Symbols: `PRICE` = standard price field (range 0.3 to 20,000), `RD_PREMIUM` = price component untouched by inflation and wages, `DEMAND` = units one consumer buys per year on average.
- Standard price: `P_standard = PRICE (adjusted by city wage level and inflation) + RD_PREMIUM`. Worked example from the official modding page: a smart phone with PRICE = 600 and RD_PREMIUM = 200 has a standard selling price of 600 + 200 = 800.
- Price rating: selling above the standard price lowers the product's price rating; selling below raises it. Overall rating = price, quality and brand ratings combined by the product's PRICE_CN, QUALITY_CN and BRAND_CN concern weights (each 0–100). One worked case in the official beginner guide: a car with overall rating 6, brand 0 and quality 35 sold almost nothing until the price was cut.
- Production choice: the firm is a layout of functional units (purchasing, manufacturing, sales, inventory) inside farms, factories, stores and warehouses; the player or an AI executive picks suppliers and prices. An executive's pricing policy slider runs from "Maximize Profit Margin" to "Maximize Market Share".
- Stocks or flows: real stocks. Firms hold inventory; factories keep producing and purchasing units keep buying inputs while inventory space remains, and when inventory is full, demand drops — so a full warehouse, not weak sales, can be what stops a chain.
- Transport: freight is a per-product cost index (FREIGHT, 1–100) plus distance; the further apart two firms are, the higher the freight cost, and suppliers do not pay it. Seaports import semi-products and raw materials between cities.
- Demand shifts: a new product absorbs an old one's demand at a speed = (overall rating difference) × OUTSPEED × a constant; e.g. smart phones (OUTSPEED 20) phase out camera phones four times as fast as tablets (OUTSPEED 5) phase out notebooks.

## Anno 1800 (Ubisoft) — physical tons, fixed trader prices

Goods are physical stocks measured in tons, stored per island and moved by carts and ships. There is no supply-and-demand price curve: each good has fixed trading prices in trader offers, passive trade buys and sells at set per-ton prices, and specific characters pay special prices for specific goods. Income from your own population comes from taxes on residences whose needs are supplied, not from selling them goods at a floating price.

- Recipe rule: producing 1 ton of a product consumes 1 ton of every required input. Chains stay balanced by matching building output rates, not prices. Worked example from the wiki: the steel beams chain's perfect ratio is 2 furnaces to 3 steelworks; one fishery supplies 80 farmer residences (up to 800 farmers).
- Production choice: there are no alternative recipes per building; the choice is which chains to build, in what ratio, and which items and specialists modify them.
- Transport: ships carry cargo in slots of up to 50 tons of one good; trade routes automate loading and unloading between islands and regions, and passive trade lets visiting ships buy or sell at your trading post against a minimum-stock setting you choose per good per island.
- What breaks a chain: a missing physical delivery. Production buildings hold only a small internal store; inputs must be carted from a warehouse or a producing building, and residences drain island stock continuously at their combined consumption rate, so one stalled input starves every downstream building.

## Offworld Trading Company (Mohawk Games) — one shared market, price moves per unit traded

All companies on Mars trade 13 resources in one shared market, in real time. Prices are not computed from production totals: producing a resource, or consuming it from your own stockpile, does not move the price at all. Only buying and selling on the market moves it, plus colony demand, hacker-array fakes, a small constant base demand that slowly pushes prices up, and random events.

- Per-unit repricing: every unit in a transaction is priced individually as the price moves during the trade. Worked example from a developer-era forum answer: buying 100 units of a resource displayed at $20 actually costs $2,620 (an average of $26.20 per unit), because each unit bought raises the price of the next.
- Stocks or flows: real stockpiles, except power, which cannot be stockpiled. Life-support goods (water, food, oxygen, fuel, power) are auto-bought when a company runs out, which forces demand into the market.
- Production choice: buildings are placed on claimed tiles; extraction rates depend on tile richness, and processing buildings convert raw resources into steel, glass, chemicals, electronics and life support. Claims are scarce and grow only by upgrading the HQ.
- Transport: goods are shipped from buildings to HQ by freighters that burn fuel (robotic HQs use energy instead); there is one market, so there is no inter-market arbitrage — the second outlet is the offworld market, unlocked at HQ level 4, whose prices start lower and rise slowly.
- What breaks a chain: price itself. A rival can dump a stockpile to crash your product's price, fake a shortage or surplus with a hacker array, or sabotage production on the black market; debt taken on to buy inputs lowers your share price and invites a buyout.

## Evidence table

| # | Claim | Number and unit | Short proof (quoted, ≤14 words) | URL | Date read | Source |
|---|---|---|---|---|---|---|
| 1 | Victoria 3: price varies around each good's base cost | ±75% of base price | "up to 75% more expensive or cheaper than the base price" | https://vic3.paradoxwikis.com/Oil | 2026-12-25 | secondary |
| 2 | Victoria 3: price band in absolute terms | 25% to 175% of base price | "Prices can range from 25% to 175% of the base price" | https://games.gg/victoria-3/guides/victoria-3-market-system-guide/ | 2026-12-25 | secondary |
| 3 | Victoria 3: base MAPI blending local and market price | 75% base MAPI | "MAPI determines the blend between national market price and the state's own" | https://games.gg/victoria-3/guides/victoria-3-market-system-guide/ | 2026-12-25 | secondary |
| 4 | Victoria 3: shortage trigger and worst throughput penalty | buy ≥ 2× sell; −75% throughput | "buy orders for a good exceed sell orders by at least double" | https://games.gg/victoria-3/guides/victoria-3-market-system-guide/ | 2026-12-25 | secondary |
| 5 | Victoria 3: a production method is a building's mode of operation | none | "Production methods represent a building's mode of operation" | https://vic3.paradoxwikis.com/Production_method | 2026-12-25 | secondary |
| 6 | EU5: market price depends on supply, demand and Price Stability | none | "The market price of all goods on it depends on supply and demand" | https://eu5.paradoxwikis.com/Trade | 2026-12-25 | secondary |
| 7 | EU5: prices drift toward a target price | none | "Prices trend up or down towards a target price" | https://eu5.paradoxwikis.com/Trade | 2026-12-25 | secondary |
| 8 | EU5: trade capacity cost grows with quantity, transport cost, distance | none | "based on the amount of goods to trade multiplied by" | https://eu5.paradoxwikis.com/Trade | 2026-12-25 | secondary |
| 9 | EU5: trade route maintenance per capacity used | −0.25 gold per capacity | "maintenance cost for each trade route is -0.25 per trade capacity used" | https://eu5.paradoxwikis.com/Trade | 2026-12-25 | secondary |
| 10 | Capitalism Lab: standard price field range for a product type | 0.3 to 20,000 | "The standard price of the product" | https://www.capitalismlab.com/mod/advanced-modding/advanced-modding-products/ | 2026-12-25 | primary |
| 11 | Capitalism Lab: smart phone standard selling price | 600 + 200 = 800 | "Smart Phone's PRICE is 600 and RD_PREMIUM is 200" | https://www.capitalismlab.com/mod/advanced-modding/advanced-modding-products/ | 2026-12-25 | primary |
| 12 | Capitalism Lab: DEMAND is per-consumer annual demand | units per consumer per year | "annual demand from a single consumer for the product on average" | https://www.capitalismlab.com/mod/advanced-modding/advanced-modding-products/ | 2026-12-25 | primary |
| 13 | Capitalism Lab: freight cost rises with distance between firms | none | "The further away they are from each other, the higher the cost of freight" | https://www.capitalismlab.com/beginners-guide-gameplay-basics/ | 2026-12-25 | primary |
| 14 | Capitalism Lab: a car with rating 6, brand 0, quality 35 barely sells | overall rating 6; quality 35 | "Brand is zero, the Quality is only 35 and the price is too high" | https://www.capitalismlab.com/beginners-guide-gameplay-basics/ | 2026-12-25 | primary |
| 15 | Capitalism Lab: production continues while inventory space remains | none | "Factories will always keep producing and purchasing units will keep buying inputs" | https://www.capitalismlab.com/beginners-guide-gameplay-basics/ | 2026-12-25 | primary |
| 16 | Anno 1800: one ton of output consumes one ton of each input | 1 ton per input | "1 ton of every required resource is consumed" | https://anno1800.fandom.com/wiki/Production_chains | 2026-12-25 | secondary |
| 17 | Anno 1800: goods are physical, stored per island | tons in island storage | "Goods are physical resources which can be stored in island's storage" | https://anno1800.fandom.com/wiki/Goods | 2026-12-25 | secondary |
| 18 | Anno 1800: ship cargo slot capacity | 50 tons per slot | "Ships possess cargo slots, each storing up to 50 tons of one good" | https://anno1800.fandom.com/wiki/Goods | 2026-12-25 | secondary |
| 19 | Offworld Trading Company: only market trades move prices | none | "prices will only change if something traded on the market" | https://steamcommunity.com/app/271240/discussions/0/1486613649679786014/ | 2026-12-25 | secondary |
| 20 | Offworld Trading Company: bulk buy reprices per unit | 100 units at $20 shown cost $2,620 | "the purchase actually requires $2,620" | https://steamcommunity.com/app/271240/discussions/0/1486613649679786014/ | 2026-12-25 | secondary |

## Five facts that surprised me most

1. Victoria 3 creates or destroys money whenever buy and sell orders differ — the market is an accounting device, not a warehouse (rows 1–2).
2. In Offworld Trading Company, producing or consuming a resource moves its price by zero; only trades do (row 19).
3. Capitalism Lab splits a standard price into an inflation-linked part and an R&D part that inflation never touches (row 11).
4. Anno 1800 has no market price mechanism at all — chains are balanced by building ratios and physical carts, while Victoria 3, in the same genre shelf, has no physical goods at all (rows 16–17 vs 1).
5. EU5's own wiki tells you to import by trade order instead of letting burghers do it, because the two kinds of trade move effective supply by different amounts (row 7).

## What the sources disagree about

- Offworld Trading Company forum posters disagree with each other: one calls prices "basically random", another lists five deterministic drivers, and a third says starting prices are random while later movement is not.
- The EU5 wiki's Market page is marked as partly verified for a pre-release version, while its Goods page is verified for version 1.3, so the wiki itself does not present one settled version of the price rules.
- A Victoria 3 guide states the shortage throughput penalty caps at −75%; the same guide's own recovery description implies the penalty can sit at a non-zero value after the shortage ends, which the wiki's Goods page does not mention at all.
- Capitalism Lab's official pages describe the overall rating only through its three inputs and concern weights; a closed-form rating formula circulates only in user forum posts, not in any official page opened.

## Not found

- EU5's exact target-price formula with symbols and the Price Stability values per Age: the wiki renders the formulas as images that do not appear in the page text. Tried https://eu5.paradoxwikis.com/Trade and https://eu5.paradoxwikis.com/Pop_Needs
- A closed-form price-step formula for Offworld Trading Company (how much one unit bought moves the price): only the per-unit repricing behaviour is described. Tried https://wiki.offworldgame.com/index.php?title=Starting_Tips&oldid=431 and https://steamcommunity.com/app/271240/discussions/0/1486613649679786014/
- Capitalism Lab's exact overall-rating formula combining price, quality and brand ratings: official pages give the fields and the concern weights, not the combination. Tried https://www.capitalismlab.com/mod/advanced-modding/advanced-modding-products/ and https://www.capitalismlab.com/beginners-guide-gameplay-basics/
- Any supply-and-demand price formula for Anno 1800: none exists in the wiki's Trade or Goods pages; prices there are per-trader offers. Tried https://anno1800.fandom.com/wiki/Trade and https://anno1800.fandom.com/wiki/Goods
- The full text of Victoria 3 Dev Diary #9 (National Markets): the Steam announcement link found for it opened Dev Diary #11 (Employment and Qualifications) instead. Tried https://steamcommunity.com/games/529340/announcements/detail/2977428247147753127
