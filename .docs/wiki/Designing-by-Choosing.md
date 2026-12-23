# Designing by Choosing

A garment can be made without drawing a line. A design is a kind of garment, a neckline, and up to eight knobs from 0 to 100 such as length, fit and flare. The app checks that a person can wear it, drafts the pattern on the body in the project, sews it and places it round the body.

## The garments

| Worn above | In one piece | Worn below |
| --- | --- | --- |
| top, shirt, áo bà ba, hoodie, jacket, waistcoat | dress, áo dài, jumpsuit | skirt, pleated skirt, tiered skirt, trousers, joggers |

The necks are round, V, boat, square, stand collar, shirt collar, hood and thin straps; each garment offers those that suit it. Shirts, áo bà ba and waistcoats button in front, and so does a dress with a shirt collar. A jacket has a zip in front. Hoodies and joggers are pulled on and count on a knit; the others can have a zip in the back, and trousers without one get an elastic waist.

## The commands

1. `design_options` lists the garments, their knobs with what the two ends give, and a design to start from.
2. `design_read` turns a sentence in Vietnamese or English into a design ("áo dài đỏ cổ thuyền tay loe", "knee length red dress"), or changes the design on screen ("dài hơn, bớt xoè"). It needs no model and no network, and says which words it did not understand and what the garment cannot have yet.
3. `design_preview` shows a design without making it: finished sizes, a flat sketch, and the smallest changes that let a person breathe, sit, walk and get into it, with the reason for each.
4. `design_ideas` gives several designs that differ as much as they can around one. The same `seed` gives the same ideas.
5. `design_make` makes the garment, as one step that undo takes back. Then `sim_reset` and `sim_step` drape it.
6. `design_print` writes a sewing kit as a PDF: the pattern in full size with seam allowance on A4 pages that are glued together, a 5 cm square to check the print scale, how much cloth to buy and the steps to sew it. With `measures` (height, bust, waist and hip in centimetres) it is drafted for the person who will wear it instead of the body on screen.

The project remembers its design, so it can be designed further after it is opened again. Making the design again replaces edits made to its panels by hand; the cloth is kept.

## What the pattern is

Pieces are drawn to the finished sizes without seam allowance: a front that is whole or in two halves, a back, set-in sleeves with or without cuffs, a stand, a collar that falls over its stand, a hood in two halves, patch pockets, bands of rib knit, skirts whose flare goes into the whole width, knife pleats that hide twice what they show, tiers gathered into the one above, a waistband, and a front and back for each leg. A dress with a wide skirt is cut apart at the waist. The two sides of every seam have the same length, apart from two percent that a sleeve cap is eased into its armhole and from edges that are gathered or stretched on purpose: tiers, cuffs and bands.

## Limits

- The allowances for breathing, sitting and walking are common working values, not measurements of our own.
- There are no darts, lapels, puff sleeves, ruffles or prints yet, pockets come only on shirts, áo bà ba and hoodies, and a zip, buttons and buttonholes are in the printed kit but not in 3D. `design_read` names such words under `later`.
- The printed kit is drafted from measurements and has not been tried on a person. Sew a first one in cheap cloth.
- A body of the library that has not been posed stretches its arms to be dressed (`body_pose` with `fitting`), because a straight sleeve crumples over a bent elbow. A pose of your own is kept.
- A body needs a skeleton with arms and a neck. A body with sizes that nothing can be drafted for is refused.
