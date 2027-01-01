# Color and palettes: research notes

These notes cover color and palettes in Western oil painting practice, and rule-based palette generation. They cover limited palettes, pigment behavior, mixing practice, harmony and value structure, algorithmic methods, and color wheel models. Compiled 2027-01-01. This is a neutral collection of what sources say. It contains no plan and no recommendations.

## Tag legend

- `[read]` The claim was seen in the source's own text.
- `[secondary]` The claim comes from a search snippet, or from a page describing another source.
- `[estimate]` Used only where the source itself calls it an estimate.
- `(Name)` The short key points to the source list at the end.
- "commonly asserted; no source read" marks a common claim with no source found.

Notes on reading:

- Several quotes come from scanned old books. Obvious scanning errors were corrected. Wording was not changed.
- Handprint is about watercolor. Golden and Winsor & Newton pages sometimes discuss acrylic. Each case is marked where it matters.

---

## A. Limited palettes painters use

### A.1 The Zorn palette

- The usual modern description is four paints: yellow ochre, ivory black, vermilion, and titanium white. Cadmium red light often replaces vermilion. `[read]` (DrawPaint)
- A period statement comes from the painter Birge Harrison: "The distinguished Swedish artist, Zorn, uses but two colors — vermilion and yellow ochre; his two other pigments, black and white, being the negation of color." `[read]` (Harrison)
- Harrison gives this as an example of experienced painters using fewer pigments: "the more experienced the artist, the more limited is his palette." `[read]` (Harrison)
- A teaching blog states the limits. There is no blue, so the closest thing is "a cool gray" from black and white. Saturated greens and purples cannot be mixed. The author finds it better suited to portraits than landscape. `[read]` (DrawPaint)
- The same blog reports that some teachers use it after monochrome and before fuller palettes, because it limits decisions. `[read]` (DrawPaint)
- The four-color account is disputed. A 2023 Zornmuseet study by Emma Jansson reports that Zorn's palette also included modern synthetic pigments. Seventeen tubes of cobalt are reportedly among 243 tubes left in the studio. `[secondary]` (NatPig-Zorn, via search)
- A layer table for *Self-Portrait in Red* reportedly lists cobalt blue, viridian, zinc white, and vermilion. `[secondary]` (NatPig-Zorn, via search)
- The blog author replies that tubes in a studio do not show what was used in a given picture, and that the museum palettes show the four colors in prominent places. `[read]` (DrawPaint)
- Historical lead white (PW1) is replaced by titanium (PW6) in the modern version, reportedly for toxicity reasons. `[secondary]` (NatPig-Zorn)

### A.2 Earth palettes and Rembrandt-style triads

- Golden's Williamsburg article proposes a palette "informed by" Rembrandt: Ivory Black (PBk9), Yellow Ochre (PY43), Italian Pompeii Red (PR102), and Flake White (PW1). `[read]` (Golden-Limited)
- "Ivory Black is the 'blue' in this limited palette, creating cool dark mixtures." `[read]` (Golden-Limited)
- The stated use is painting "overall warm muted tones" and learning subtle tonal shifts. `[read]` (Golden-Limited)
- The article quotes the National Gallery study of Rembrandt by Roy and Kirby: "the total number of pigments he regularly used was not large, especially if the natural earth colours which contribute substantially to the palette were treated as a single group." `[secondary]` (Golden-Limited, quoting Roy and Kirby)
- Harold Speed advised students to start with two colors only, a warm and a cold: "Blue-black for the cold, with possibly a very little cobalt blue with it, and Venetian red or light red for the warm." `[read]` (Speed)
- His reasons were to learn warm and cool opposition one difficulty at a time, and to learn clean handling. "Fine colouring usually results from a simple palette the range of which has been fully used." `[read]` (Speed)

### A.3 Primary triads

- Golden suggests starting with three colors, "a yellow, a red, and a blue," to build mixing confidence. `[read]` (Golden-Limited)
- Its modern triad is Benzimidazolone Yellow Medium (PY154), Quinacridone Magenta (PR122), Phthalo Blue GS (PB15:3), and Titanium White (PW6). The stated advantage is "clarity, vibrance, and clean mixing." `[read]` (Golden-Limited)
- Its Williamsburg oil version uses Permanent Yellow Medium (PY74, PY65) with the same magenta and blue. `[read]` (Golden-Limited)
- A Sargent-inspired triad is Prussian Blue (PB27), Cadmium Red Vermilion, Cadmium Yellow Light (PY35), and a white. It is narrowed from pigments found in eleven Sargent watercolors. `[read]` (Golden-Limited)
- Gamblin's Scott Gellatly names Hansa Yellow Medium, Quinacridone Red, and Phthalo Blue as the best three-color primary set, because they give "the greatest access to clean mixing secondaries." `[read]` (Gamblin-QA)
- MacEvoy describes a primary triad of light yellow (PY151, PY154, or PY97), magenta (PR122 or PV19), and cyan (PB15:3 or PB17). `[read]` (HP-Wheel13)
- MacEvoy's stated justification is gamut: a triad of high-chroma paints "has the largest gamut in comparison to any other selection of three paints." He also notes that some painters pick dull primaries on purpose to get a unified mood. `[read]` (HP-Wheel13)
- He also says primaries are arbitrary: "there is nothing fundamental about one paint as opposed to any other." `[read]` (HP-Wheel13)
- A four-paint "artist's primaries" set is yellow, red, blue, and green, for example PY153, PV19, PB15:3, PG36. He calls it probably the best way for a novice to learn mixing by quadrants. `[read]` (HP-4)

### A.4 Split primary (warm and cool of each)

- The palette has a warm and a cool version of each primary. A version attributed to Nita Leland is: cadmium lemon (PY35) or PY175; cadmium yellow (PY35) or PY153; cadmium scarlet (PR108) or pyrrole red (PR254); quinacridone rose (PV19) or carmine; ultramarine (PB29); phthalo blue GS (PB15:3). `[read]` (HP-Mix)
- The stated rationale is that mixing two paints that "lean toward each other" avoids bringing in the third primary and dulling the result. `[read]` (HP-Mix, describing advocates)
- Gellatly uses a six-color split primary palette for plein air, mixing mineral and modern pigments. He says opaque cadmiums help in the lighter values. `[read]` (Gamblin-QA)
- MacEvoy rejects the rationale. "In brief, the split primary palette is based on 19th century color ideas that have nothing to do with the facts of color perception and color mixing as we understand them today." `[read]` (HP-Mix)
- His gamut comparison on CIECAM finds that the split palette gives dull greens and violets, and that six evenly spaced paints cover more. This is shown for watercolor. `[read]` (HP-Mix)
- He allows one valid use: choosing where the dull mixtures fall, which can suggest a colored light. `[read]` (HP-Mix)

### A.5 Secondary palette (six evenly spaced paints)

- MacEvoy recommends: PY150, cadmium scarlet (PR108), quinacridone magenta (PR122), ultramarine (PB29), phthalo blue GS (PB15:3), phthalo green YS (PG36). `[read]` (HP-2nd)
- Stated reasons: three built-in complement pairs, maximum chroma for six paints, pigment variety, and two-paint convenience. `[read]` (HP-2nd)
- "As Voltaire might say, this is the best of all possible minimal palettes." `[read]` (HP-2nd)

### A.6 Manufacturer palettes

- Gamblin's "Landscape Palette" is Robert Gamblin's favorite: Hansa Yellow Light, Cadmium Yellow Medium, Naples Yellow, Yellow Ochre, Cadmium Orange, Cadmium Red Light, Alizarin Permanent, Ultramarine Violet, Ultramarine Blue, Cobalt Blue, Manganese Blue Hue, Cadmium Green, Sap Green, Viridian, Van Dyke Brown, Flake White Replacement. That is 16 tubes. The page also calls it a basic palette for floral still life. `[read]` (Gamblin-Land)
- Gamblin's "Basic High Key Palette" is Hansa Yellow Light, Hansa Yellow Medium, Napthol Scarlet, Quinacridone Red, Phthalo Blue, Manganese Blue Hue, Phthalo Emerald, Ivory Black, and Titanium Zinc White. The page suggests gray paints for more natural tints. `[read]` (Gamblin-High)
- The two Gamblin pages give a temperature or opacity note for most paints but no pigment index codes. `[read]` (Gamblin-Land, Gamblin-High)
- Gellatly says, "I personally like color palettes that are between 6 and 9 colors." `[read]` (Gamblin-QA)
- Golden's eight-color mixing set is a yellow (Benzimidazolone or Hansa Yellow Medium, depending on the page version), Quinacridone Magenta, Phthalo Blue GS, Naphthol Red Light, Phthalo Green BS, Yellow Ochre, Titanium White, and Zinc White. It leaves out black because green and red mix one. This is an acrylic guide. `[read]` (Golden-Mix, Golden-8)
- Winsor & Newton's artists' oil introductory set lists Winsor Yellow, Alizarin Crimson, French Ultramarine (listed in the snippet as "Green Ultramarine Hue"), Winsor Blue (Red Shade), Winsor Green, Yellow Ochre, Indian Red, Burnt Umber, Ivory Black, and Titanium White. `[secondary]` (search snippet of retailer listing)
- Michael Harding's student guide reportedly suggests three primaries plus white, and argues that five or six tubes of quality paint teach more than a large cheap set. `[secondary]` (Harding, search snippet; page text did not load)

### A.7 Palettes of named painters and teachers

From Speed's "note on palettes" (first published 1920s). All `[read]` (Speed). Names are as he gives them.

| Painter | Regular palette | Occasional |
|---|---|---|
| D. Y. Cameron | White, Naples yellow, cadmium, yellow ochre, vermilion, rose madder, Venetian red, cerulean, cobalt, French ultramarine | Genuine ultramarine, burnt sienna, ivory black, oxide of chromium |
| George Clausen | Lemon chrome, chrome yellow, orange chrome, Chinese vermilion, light red, yellow ochre, flake white, cobalt, French ultramarine, emerald green, blue-black, burnt sienna | Other vermilion, rose madder, cobalt violet, golden ochre, Cologne earth, vine or ivory black |
| William Orpen | Ivory black, burnt sienna, raw umber, light red, white, permanent yellow, yellow ochre, deep cadmium, vermilion, cerulean, cobalt, viridian | Rose madder |
| Glyn Philpot | Light red, Indian red, vermilion, white, yellow ochre, raw and burnt umber, ivory black, cerulean, cobalt, terre verte, burnt sienna (some marked occasional in the original) | Rose madder, golden ochre, Vandyke brown, ultramarine ash |
| Charles Ricketts | White, blue-black, transparent brown, Venetian red, Indian red, terra d'Italie, terre verte, cerulean | Glazes: chromium oxide, madder, cyanine blue, burnt sienna, cobalt |
| Charles Shannon | Flake white, Naples yellow, terra d'Italie, alizarin, vermilion, Indian red, madder, transparent brown, cerulean, cobalt, cyanine, viridian, terre verte, ivory black | Raw sienna, yellow ochre, burnt sienna, ultramarine, cobalt green |
| Charles Sims (oil) | Flake white, pale cadmium, yellow ochre, light red, ruby madder, French ultramarine, viridian, burnt sienna, blue-black | Vermilion, cerulean, terre verte, Prussian blue |
| P. Wilson Steer | Flake white, light red, Chinese vermilion, Indian red, rose madder, raw umber, burnt sienna, two other browns, yellow ochre, brown ochre, strontian, lemon and deep chrome, two greens, blue-black, cobalt, cerulean, ultramarine, Prussian blue | — |

- Speed's own advice was to vary the palette by subject and use the fewest colors. "Nothing ensures harmony of colour so easily as a very limited palette." He thought a fixed full palette set out before every job was "a mistake." `[read]` (Speed)
- Cameron reportedly found that blue and red gave the deepest tones, and rarely needed anything darker than ultramarine. `[read]` (Speed)

From Daniel Parkhurst, *The Painter in Oil* (1898). All `[read]` (Parkhurst).

- **Cheap palette:** white, Naples yellow, Venetian red, yellow ochre, light red, Roman ochre, Indian red, transparent gold ochre, burnt sienna, raw umber, permanent blue, ivory black, terre verte. "You can get no high key with it."
- **All-round palette:** white, strontian yellow, orange vermilion, cadmium yellow, rose madder, orange cadmium, burnt sienna, yellow ochre, raw umber, cobalt, ultramarine, ivory black, terre verte.
- **Landscape palette:** white, strontian yellow, orange vermilion, cadmium yellow, pink madder, orange cadmium, rose madder, yellow ochre, cobalt, ultramarine, viridian, emerald green. It has no browns or blacks, which are to be mixed "so as to give more life and vibration."

### A.8 Number of paints and learning load

- Six paints give 15 two-paint pairs, 12 give 66, and 18 give 153. MacEvoy argues that fewer paints are learned faster. `[read]` (HP-Mix)

---

## B. Pigment properties that matter in mixing

### B.1 Tinting strength

- Golden's definition: "the ability of a color to change the character of another color." It is tested by adding the same amount of titanium white to each. `[read]` (Golden-Mix)
- MacEvoy's handbook test is a paintout of 10 parts titanium white to 1 part paint. `[read]` (HP-Pigment)
- "Phthalocyanine blue has a tinting strength 40 times greater than ultramarine blue." `[read]` (HP-Mix) He also says it is twice that of Prussian blue. `[read]` (HP-Pigment)
- Smaller particles and synthetic organic pigments generally tint more strongly than coarse or mineral pigments. `[read]` (HP-Pigment)
- Golden ranks its mixing set: Phthalo Blue and Green highest, then Naphthol Red Light and Quinacridone Magenta. The yellow has "very little tinting strength." A bright green takes about 1 part phthalo green to 9 or 10 parts yellow. `[read]` (Golden-Mix)
- Gamblin: modern organics "are more transparent and have incredibly high tinting strengths." On phthalos, "A little bit goes a long way." `[read]` (Gamblin-QA)
- Gellatly ties the overpowering complaint to phthalos and presents it as something to learn, not a fault. `[read]` (Gamblin-QA)
- MacEvoy lists what makes one paint dominate: concentration, tinting strength, darker value, warm hue, and opacity. His rule is to add the dominant paint in small amounts to the weaker one. `[read]` (HP-Mix)
- Makers may add pigment to weak colors or fillers to strong ones to even them out. MacEvoy says this reduces clarity. `[read]` (HP-Mix)

### B.2 Opacity and transparency

- Golden: most organic pigments have high chroma, high tinting strength, and "exceptional transparency." Most inorganic pigments have lower chroma and tinting strength and more opacity. Zinc white is an exception. `[read]` (Golden-Mix)
- In oils and acrylics, smaller particles give more transparency. `[read]` (HP-Pigment)
- Pigments look transparent when their refractive index is close to that of the binder. `[read]` (HP-Pigment)
- Speed: "Every pigment is capable of yielding two distinct hues," one thin and transparent, one solid with white. Indian red thinned over white looks crimson. Ivory black thinned looks warm brown, and with white looks almost blue. `[read]` (Speed)
- Gamblin's Chromatic Black is described as very transparent, so it can darken transparent colors without making them opaque. `[read]` (Gamblin-QA)
- Opaque cadmiums are valued for lights in direct painting. `[read]` (Gamblin-QA)

### B.3 Masstone and undertone

- Masstone is paint thick enough to hide the ground. Undertone shows when it is spread thin. Cadmiums and cobalts look similar both ways. Quinacridones and phthalos can differ a lot. `[read]` (Golden-Mix)
- The undertone or tint is usually lighter, lower in chroma, and slightly different in hue. In many dark paints, chroma first rises on dilution. `[read]` (HP-Pigment)
- Phthalo blue "shifts from purple to turquoise" as white is added. Saturation can rise with white before falling. `[read]` (Mixbox)

### B.4 Warm and cool bias

- Speed: "All colours are made warmer when painted over light grounds transparently, and all colours are made colder when mixed with white. And the more white that is mixed with them, the colder they get." Vermilion or rose madder with much white turns "almost purple." `[read]` (Speed)
- MacEvoy says warm/cool is not a single agreed scale. Some put the warmest point at red-orange (hue angle about 40–45 in CIELAB) and the coolest at green-blue (about 220–235). Others use yellow against violet-blue. `[read]` (HP-Temp)
- "There is no such thing as a universally 'warmest' color — or 'coolest' color, either." `[read]` (HP-Temp)
- He suggests green and violet ranges are neither warm nor cool. `[read]` (HP-Temp)
- He argues that effects credited to warmth come mostly from higher lightness or chroma. `[read]` (HP-Temp)
- Parkhurst says warmth is mainly association. `[read]` (Parkhurst)

### B.5 Whites

Sources disagree on temperature.

- Golden: "Titanium White is cooler and will create mixes with more bluish and purple tones" than lead-based Flake White. `[read]` (Golden-Limited)
- Gamblin's current article says temperature comes from the binder oil: "Linseed oil whites are warmer; safflower oil whites are neutral in color." It adds that for most oil painters this is not an important factor. `[read]` (Gamblin-White)
- Older Gamblin text reportedly found titanium whites brighter and more neutral than lead whites. `[secondary]` (search snippet)
- Gamblin: Titanium White and Radiant White reflect 97% of light against 93–95% for the lead whites tested. Lead and translucent whites suit work that shows translucency of skin. `[read]` (Gamblin-White)
- Gamblin: Zinc White is the weakest tinting and most transparent. It makes a brittle film and should not be the primary white on stretched fabric. `[read]` (Gamblin-White)
- Robert Gamblin prefers Titanium Zinc White as an all-round white because colors mixed into it "are not overwhelmed." `[read]` (Gamblin-White)
- Winsor & Newton (acrylic): with phthalo blue, Mixing White keeps saturation, while "The Titanium White lightens, pastelizes and mutes the colour." Both are said to use the same pigment with different tinting power. `[read]` (WN-White)
- Parkhurst: "White always grays and flattens the color. Don't put it into a warm, rich color unless it belongs there." `[read]` (Parkhurst)
- "Chalky": one instructor says too much white makes things "chalky and dull." `[read]` (Fussell, Realism Today) Gamblin product text reportedly says Titanium Zinc White gives less "chalky" mixtures. `[secondary]`

### B.6 Documented pair behaviors

- **Ultramarine with cadmium yellow.** No source was found that tests and explains this exact pair. Golden says the inorganic triad of cadmium red light, cadmium yellow medium, and ultramarine gives "lower values and chromas" than an organic triad. `[read]` (Golden-Mix) MacEvoy calls ultramarine the warmest blue that will still mix a green with a middle or light yellow. `[read]` (HP-Green) He also says blue plus yellow mixtures make "a subdued peak of 'green' reflectance and a raised 'red' reflectance," shifting toward dull yellow, and calls these excellent landscape greens. `[read]` (HP-Green) The specific claim "ultramarine plus cadmium yellow gives a dull green" is otherwise commonly asserted; no source read.
- **Prussian blue with chrome yellow** makes "a strong, crude green" which Parkhurst grays with a little red, or with ochre and a little ultramarine. `[read]` (Parkhurst)
- **Pyrrole orange** (PO73) mixes less saturated results with yellow and violet-red than the slightly duller cadmium orange. `[read]` (HP-2nd)
- **Earth yellows and cadmiums with phthalos** can separate in wet watercolor and look dull or opaque. `[read]` (HP-Green)
- **Cerulean with earths** turns out unusually dull. Cobalt with earths or quinacridones gives lively, speckled grays. Watercolor. `[read]` (HP-Neutrals)
- **Two synthetic organics** (a phthalo with a pyrrole) give very dark, clean grays that can look "visually boring" across large areas. `[read]` (HP-Neutrals)
- **Mineral versus modern reds.** Cadmium red grays down naturally in tints, while naphthol red stays intense. `[secondary]` (Gamblin, search snippet)

### B.7 Staining

- Staining in MacEvoy's sense is a watercolor matter: resistance to lifting. He says it is not an inherent property of a pigment, but depends on paint and paper too. `[read]` (HP-Pigment)
- No source read treats staining as a factor in oil mixing.

---

## C. Mixing practice

### C.1 Lowering chroma: complement, gray, or black

- Golden: a complement lowers chroma but also changes value. To keep value, add a neutral gray of the same value, or a gray made from the complement black plus white. `[read]` (Golden-Mix)
- Golden: a gray of matching value also adds opacity without shifting value, while lowering chroma. `[read]` (Golden-Mix)
- Gamblin's grays are sold as giving "predictable, yet very satisfying color mixtures." `[read]` (Gamblin-Exp) Portland Cool Grey is reportedly suggested for lowering the chroma of violets, blues, and greens. `[secondary]`
- Gamblin: "Traditional black pigments can easily make color mixtures 'dirty.' Chromatic Black is different; it contains no black pigment." `[read]` (Gamblin-Exp)
- Gamblin also sells and recommends black pigments. Ivory Black is its "general mixing black with moderate tinting strength." `[read]` (Gamblin-High) Gellatly calls Mars Black strong and opaque, Black Spinel neutral in tints, Payne's Grey the coolest, and Van Dyke Brown the warmest. `[read]` (Gamblin-QA)
- MacEvoy: black paint in small amounts "is also an effective neutralizer" for greens. `[read]` (HP-Green) A touch of black in lemon or middle yellow makes a good dull green. `[read]` (HP-Green)
- Parkhurst: when a rich color is wanted, mix it strong first and then gray it. For a delicate color, start delicate. `[read]` (Parkhurst)

### C.2 Mixing darks without black

- Gamblin names common mixed blacks: burnt sienna with ultramarine, and sap green with alizarin. Chromatic Black is Phthalo Emerald with Quinacridone Red. `[read]` (Gamblin-QA)
- Golden: "Phthalo Green and Naphthol Red Light are almost directly opposite," and their mix "will yield a simple black." `[read]` (Golden-Mix)
- Parkhurst: "The blackest note may be gotten with ultramarine and rose madder with a little veridian if too purple." `[read]` (Parkhurst)
- MacEvoy lists near-gray partners for watercolor. Phthalo green BS neutralizes with pyrrole scarlet (PR255) or perylene maroon (PR179). Prussian blue pairs with Venetian red (PR101). Phthalo turquoise pairs with perinone orange (PO43). Burnt sienna and Venetian red are the "workhorse" neutralizers. `[read]` (HP-Neutrals)
- Ultramarine with burnt sienna gives a gray "slightly biased toward red." `[read]` (HP-Neutrals)
- Speed valued two black pigments, a warm and a blue-black, for a wide range of warm and cool grays. `[read]` (Speed)

### C.3 Mixing complements are not fixed

- Any three paints whose mixing triangle encloses neutral can make a gray in the right proportions. Some two-paint pairs also do, and can often make a darker neutral. `[read]` (HP-Neutrals)
- "The truth is that you can't show mixing complements as a color wheel." `[read]` (HP-Neutrals)
- Most mixing complements for blues and blue-greens lie between carmine and deep yellow. Yellow has almost no role as a mixing complement, except for dull deep yellows. `[read]` (HP-Neutrals)
- MacEvoy measured his mixtures with a spectrophotometer and says published complement pairs judged by eye are often biased toward a cool "gray." `[read]` (HP-Neutrals)

### C.4 Why mixes go "muddy"

Sources give different causes.

- **Value relationships.** Speed: "What is often called muddy colour, is generally the result of bad tone relationships." He allows that lifeless color exists, but says good tone relations rescue it. A fine tonal painter's palette is often "a mass of muddy colour." `[read]` (Speed)
- **Wrong partner colors.** Parkhurst: muddy color comes from not knowing how colors affect each other. A mix can look right on the palette and turn to mud on canvas when it picks up the paint already there. `[read]` (Parkhurst)
- **Overmixing and too many paints.** "Over-mixing makes color muddy sometimes, especially when more than three colors are used." `[read]` (Parkhurst)
- **Dirty tools.** "Using dirty brushes causes muddy color." `[read]` (Parkhurst)
- **Unintended wet-in-wet blending.** Speed describes separate touches that avoid "those muddy mixtures that come by two colours mixing with each other on the canvas." `[read]` (Speed)
- **A modern instructor's list:** low-grade materials, solvent left in the brush, overmixing on the palette, crowded mixing area, over-brushing on the canvas, more than three colors in a pile, picking up underlying paint, too much white, and opaque or earth pigments. `[read]` (Fussell)
- The same author separates mud from neutral color. Neutrals "still can have plenty of life." `[read]` (Fussell)
- **Context and temperature.** Richard Schmid is quoted: "Muddy color always turns out to be a color which is an inappropriate temperature." `[secondary]` (Fussell, quoting Schmid)
- **All three primaries.** Split-primary advocates call mixtures containing all three "mud." MacEvoy says this is a dogma. Dulling follows hue distance, not "contamination." `[read]` (HP-Mix)
- **Handling.** In watercolor, fussing with drying paint dulls the surface and makes "mud." `[read]` (HP-Neutrals)

### C.5 The general rule of chroma loss

- MacEvoy calls it saturation cost: "the farther apart two colors are on the color circle, and the duller their average chroma, the duller their mixture will be." `[read]` (HP-Mix)
- Moses Harris said in 1766 that paints to be mixed should not be as far apart as one third of the hue circle. `[secondary]` (HP-Mix, quoting Harris)

### C.6 How many pigments in a mix

- MacEvoy: a target can sometimes be hit with two paints, and "it is always possible to mix a color using three paints — provided you choose the right ones." `[read]` (HP-Mix)
- He says green mixtures "require three paints": usually two to set the hue and one to set chroma. `[read]` (HP-Green)
- Parkhurst: if three colors do not give the tint, "the chances are that you have got the wrong three." `[read]` (Parkhurst)
- Fussell: avoid more than three in one pile. `[read]` (Fussell)
- A conservation forum answer reportedly says there is no chemical limit with modern pigments. `[secondary]` (MITRA, search snippet; the thread itself did not load)
- Method advice from Parkhurst: drag one paint into another with little stirring. Each extra addition loses "vibration and life." `[read]` (Parkhurst)

### C.7 Broken color instead of palette mixing

- Parkhurst: separate spots side by side give more brilliance than the same pigments stirred together. `[read]` (Parkhurst)
- Speed describes painting one color into another on canvas so that both remain visible. `[read]` (Speed)

### C.8 Value-first mixing

- MacEvoy's planning order is hue, then chroma, then value. `[read]` (HP-Mix) For identifying near neutrals he gives warm or cool first, then hue, then saturation, and value "last of all." `[read]` (HP-Neutrals)
- In the same article he calls value essential for spatial form, and says intense hues make values harder to see. `[read]` (HP-Neutrals)
- Dow ordered study as line, then notan (dark and light massing), then color: "Good color is dependent upon good notan, and that in turn is dependent upon good spacing." `[read]` (Dow)
- Speed places tone relationships before color difficulty for students. `[read]` (Speed)

### C.9 Color strings and premixing

- Gurney premixes "a 'string' of four or five values" of each corner color of a chosen gamut. `[read]` (Gurney-Premix)
- "Premixing is the key to staying within the gamut you want. You define the range of colors, then you mix those colors and use no others." `[read]` (Gurney-2)
- Steps in a string are mixed from several tubes, because adding white or black alone "usually weakens the chroma or shifts the hues." `[read]` (Gurney-1 comments, author's reply)
- Dow advised mixing the three tones in quantity before painting studies, for example using Ivory Black and Burnt Sienna for a neutral gray. `[read]` (Dow)
- Frank Reilly reportedly taught a value-based premixed palette. `[secondary]` (Gurney post, search snippet)

---

## D. Harmony and value structure

### D.1 Historical and theoretical definitions

- Munsell: "Color harmony, as now treated, is a purely personal affair, difficult to refer to any clear principles or definite laws." `[read]` (Munsell)
- "Attempts to define the laws of harmonious color have not attained marked success." `[read]` (Munsell)
- Munsell offered his own hypothesis that "a measured and orderly relation underlies the idea of harmony." He gave three paths from a color: vertical (value), lateral (neighbor hues), and inward through neutral to the opposite. `[read]` (Munsell) This is argued by reasoning and examples, not experiment.
- MacEvoy says harmony has traditionally been defined as proportions, as equal steps in a color space, or as fixed places on a hue circle. He lists unresolved disputes, such as whether harmony is similarity or contrast. `[read]` (HP-Harmony)
- A 2023 review concludes that "objective and universally applicable criteria of colour harmony do not exist," and that most theories are restrictive and normative. `[read]` (Arnkil, abstract only)
- MacEvoy's advice is to use schemes "as guidelines for exploring color rather than as rules." `[read]` (HP-Harmony)

### D.2 The common schemes

| Scheme | Definition given | Stated by | Evidence offered |
|---|---|---|---|
| Monochromatic | One key hue mixed with white and/or black | HP-Harmony `[read]` | Craft description. Experiments support it: see E.4. |
| Analogous | Neighbor hues around a key hue; never both warm and cool | HP-Harmony `[read]` | MacEvoy cites visual demonstrations. Schloss and Palmer support hue similarity. |
| Complementary | Two opposite hues, one usually dominant | HP-Harmony; Itten via O'Donovan `[read]` | Parkhurst asserts it. Lab results are mixed or negative: see E.4. |
| Off-complementary | Near-opposite pair | HP-Harmony `[read]` | Examples from nature. |
| Split complementary | Key color, its two neighbors, and the opposite as accent | HP-Harmony `[read]` | Argued from lighting analogy. No test read. |
| Triadic | Three roughly equally spaced hues | HP-Harmony; Itten via O'Donovan `[read]` | Earlier lab work did not find it harmonious (reported by O'Donovan). |
| Tetradic | Two complement pairs forming a rectangle or square | HP-Harmony `[read]` | MacEvoy warns free mixing "can eliminate a sense of harmony altogether." |

- Itten proposed that sets of 2, 3, 4, and 6 equally spaced hues are harmonious. `[secondary]` (O'Donovan and Cohen-Or, describing Itten)
- A harmony theory attributed to Itten holds that colors harmonize if their paint mixture is neutral gray. `[secondary]` (Schloss)
- Parkhurst: "all the effects of color contrast and color harmony are due to" complements. No evidence is offered. `[read]` (Parkhurst)

### D.3 Dominant, subordinate, accent, and area

- MacEvoy: in a complementary scheme the key color normally takes more space and more mixtures. In split complementary, the opposite color is used as small saturated areas. `[read]` (HP-Harmony)
- One of his summarized historical principles: lighter or more saturated colors should occupy smaller areas than darker, duller ones. He presents it as a theory claim. `[read]` (HP-Harmony)
- Munsell: "Small bits of powerful color can be used to balance large fields of weak chroma." `[read]` (Munsell) He also shows area compensating for unequal chroma: twice as many violets to balance buttercups. The support is his color sphere and disc-mixture logic. `[read]` (Munsell)
- The 60-30-10 proportion appears in interior design writing. One designer links it to the Golden Section. No painting source or test was found. `[secondary]` (search results)

### D.4 Value keys

- MacDonald: high key has main values "clustered on the light end of the value scale, with a few spotted darks and middle values as accents." Middle key sits in the middle. Low key sits at the dark end with lighter highlights. `[read]` (MacDonald)
- He says keyed pictures have limited contrast, so some high-contrast spots are nearly always needed. A key is optional. `[read]` (MacDonald)
- He advises against evenly spaced value steps. `[read]` (MacDonald)
- He also says view direction changes natural value grouping. Looking into the sun pushes values to the ends. `[read]` (MacDonald) No evidence beyond observation is given.
- Parkhurst notes that a palette limits the reachable key. `[read]` (Parkhurst)

### D.5 Limited value groups

- Dow teaches notan exercises with two values, then three, then more. Three values are black, white, and "a tone of gray, midway between these two extremes." He allows one or two more tones if needed. `[read]` (Dow)
- MacDonald works from a few "foundation" values plus secondary values. `[read]` (MacDonald)
- Carlson's *Guide to Landscape Painting* is reported to use four tones tied to four planes: sky, ground, slanted, and upright. A plane facing the light more directly is lighter. `[secondary]` (search summaries of blogs; book not read)
- Three-value and five-value plans are both reportedly in common use. `[secondary]` (search snippet)
- The support offered is teaching experience. No controlled test of value-plan size was found.

### D.6 Warm and cool as structure

- Speed: in flesh under ordinary indoor light, half-tones are usually coolest and shadows warm. "It is on the opposition of the warm and cold colours, that the vitality of colouring very largely depends." `[read]` (Speed)
- Parkhurst: luminosity in sunlight comes from cool against warm. `[read]` (Parkhurst)
- MacEvoy roots warm/cool contrast in how vision adapts to changes in daylight color. `[read]` (HP-Temp)
- Gamblin suggests using a white that matches the temperature of the light, for harmony across the picture. `[read]` (Gamblin-White)
- MacEvoy: choosing which mixtures are dull can imply a colored light. Warm light brightens warm colors and dulls cool ones. `[read]` (HP-Mix)

### D.7 Simultaneous contrast

- The classic law, quoted by Parkhurst: "When two dissimilar colors are placed in contiguity, they are always modified in such a manner as to increase their dissimilarity." `[read]` (Parkhurst) This is Chevreul's line of work; Chevreul was not read directly.
- MacEvoy's demonstrations (screen images, informal observation) give these points. `[read]` (HP-Neutrals)
  - Shifts depend mainly on value contrast. Where value contrast is large, hue and chroma effects are muted.
  - Lighter backgrounds act more strongly than dark ones.
  - Complementary backgrounds separate areas. Analogous backgrounds unite them and can raise apparent saturation.
  - "Analogous relations are more powerful than complementary relations."
  - Near neutrals shift more than saturated colors.
- In Schloss and Palmer's experiments, preference for a figure color alone rose with hue contrast against its ground, while preference for the pair fell. `[read]` (Schloss)
- Gurney shows a neutral gray reading as blue in a warm-gamut picture and yellow in a cool one. `[read]` (Gurney-3)

### D.8 Gamut masking

- A gamut is a shape, usually a triangle, placed over the color wheel. Colors inside are used and colors outside are excluded. The corner colors are "subjective primaries." `[read]` (Gurney-2)
- The mixtures can be very gray yet read as a hue in context. `[read]` (Gurney-3)
- Support offered: demonstration paintings. `[read]` (Gurney-3)

---

## E. Rule-based and algorithmic palette generation

### E.1 Harmonic templates: Matsuda, Tokumaru, Cohen-Or

- Matsuda (1995) derived 8 hue templates and 10 tone templates from questionnaires to female students in Japan over nine years, and from fashion company color themes. O'Donovan and colleagues say that, to their knowledge, the templates had "never been rigorously evaluated." `[secondary]` (O'Donovan, describing Matsuda)
- Cohen-Or describes the Matsuda work as 80 color schemes combining hue and tone distributions, based on Itten and psychophysical research. Tokumaru et al. (2002) used them. `[read]` (Cohen-Or)
- Cohen-Or et al. (2006) use seven hue templates (i, V, L, I, T, Y, X) on the HSV wheel, plus type N for gray images, which they skip. Any template may be rotated. `[read]` (Cohen-Or)
- Sector sizes: large V, Y, X sectors 93.6°; small i, L, I, Y sectors 18°; large L sector 79.2°; T 180°. I, X, Y sector centers are 180° apart, L centers 90°. `[read]` (Cohen-Or)
- **Inputs:** an image. **Fit:** minimize hue arc distance to the template, weighted by saturation. **Output:** hues shifted toward sector centers with a Gaussian of adjustable width, with graph-cut smoothing for spatial coherence. The user may pick the template and rotation. `[read]` (Cohen-Or)
- The paper states that no formulation defines a harmonic set. Its evidence is example results. No user study was seen in the parts read. `[read]` (Cohen-Or)

### E.2 Palette-based harmonization in perceptual space: Tan, Echevarria, Gingold (2018)

- Extracts a palette from an image using geometry in RGB plus position space. Fits axis-based templates in CIE LCh, replacing sector templates. `[read]` (Tan-Harm)
- **Inputs:** image or palette, template set. **Parameters:** global hue rotation, an extra angle between axes within ±15° for some templates, per-color weights from pixel share, lightness, and chroma, and a strength β from 0 to 1. Lightness and chroma templates are also offered. `[read]` (Tan-Harm)
- The stated reason for LCh is that hue rotation keeps perceived lightness, unlike HSV. `[read]` (Tan-Harm)
- **User studies** (616 participants in total): `[read]` (Tan-Harm)
  - With images, viewers overall preferred originals to harmonized versions, and half strength to full.
  - With palettes only, harmonized palettes were preferred on average. Monochromatic, monochromatic lightness-chroma, and complementary templates were significantly preferred to originals.
  - Against random palettes, monochromatic and square templates were judged more harmonic. "Complementary and triad palettes were not."
  - People with and without color theory knowledge showed the same preferences against random palettes, while knowledgeable people favored harmonized results somewhat more against originals.

### E.3 Data-driven compatibility: O'Donovan, Agarwala, Hertzmann (2011)

- **Data:** 104,426 Adobe Kuler themes, 383,938 COLOURLovers themes of five colors, and 10,743 themes rated by 40 Mechanical Turk users each. `[read]` (O'Donovan)
- **Model:** LASSO regression selects from 334 features in RGB, CIELAB, HSV, and a Cartesian hue-saturation space. Several regressors were compared. `[read]` (O'Donovan)
- On hue templates: "no evidence is found that they predict compatible colors." Template distance "does not appear to be closely related to the rating." `[read]` (O'Donovan)
- Designers did not drift to templates unless the interface offered them. The simplest templates (monochromatic, analogous, complementary) were the most used. `[read]` (O'Donovan)
- Preferences were not the same around the wheel. Users paired green with blue or yellow more than with its complement purple. Orange often paired with cyan. `[read]` (O'Donovan)
- Themes with about two to three hues rated best on Kuler and COLOURLovers. Mechanical Turk ratings did not penalize monochrome. `[read]` (O'Donovan)
- Lightness features were among the most predictive. Dark themes rated poorly, and light-to-dark gradients were preferred. `[read]` (O'Donovan)
- Single-color preference did not match preference for combinations. `[read]` (O'Donovan)
- Limits stated by the authors include no demographics, interface bias, and rating bias. `[read]` (O'Donovan)

### E.4 Controlled experiments on harmony and preference

**Schloss and Palmer (2011)** `[read]` (Schloss)

- 48 participants rated 992 figure-ground pairs from 32 colors.
- Pair preference and harmony both rose with hue similarity. Preference leaned more on liking for each color and on lightness contrast.
- "Virtually no evidence" favored contrastive hues. Among paint complements, only orange-blue beat its neighbors.
- Cooler colors were preferred over warmer ones.
- The authors say earlier confusion came from mixing up preference, harmony, and liking a figure color on a ground.

**Ou and Luo (2006)** `[secondary]`

- 1,431 color pairs rated on a 10-category harmony scale, giving a quantitative model.
- Reported patterns: similarity in hue and chroma, difference in lightness, high lightness, and hue effects.

**Forni, Darmon, Benzaquen (arXiv, 2025)** `[read]` (Forni)

- Large online survey with 13 hues in HSL, saturation and lightness fixed.
- Averaged over hues, preference was higher in the contrast region, about 160–220° apart. This disagrees with the similarity result above.
- Preferences varied strongly with the specific hues, so "fixed-distance rules do not consistently predict human preferences."
- Blue and yellow combined well with other colors. Green with cyan combined poorly.
- Stated limits: hue only, and HSL is not perceptually uniform.

**Ou and Luo (2006) and Szabó et al. (2010)** did not find complementary or triadic hue templates harmonious for two- and three-color combinations. O'Donovan and colleagues note these studies had only 17 and 9 participants. `[secondary]` (O'Donovan)

**Westland et al. (2007)** review asks whether any laws of harmony exist. `[secondary]` (search snippet)

### E.5 Paintings and color composition

- Nakauchi et al. (2022): observers in Japan and Portugal (45 each) chose among a painting and three versions with the CIELAB gamut rotated by 90, 180, and 270°. Originals were preferred, even unfamiliar ones, and also when cut into scrambled or patchwork squares. `[read]` (Nakauchi)
- The authors suggest paintings share statistical regularities in color. Rotation keeps lightness, mean chromaticity, and saturation. `[read]` (Nakauchi)
- Earlier studies by the same circle found viewers pick rotations near the original. `[secondary]` (Nakauchi introduction)
- Their introduction also reports that painters' gamuts tend to share a blue-yellow elongation with natural scenes. `[secondary]` (Nakauchi)

### E.6 Palette extraction and learned palette models

- Phan, Fu, Chan (2017): 40 paintings for each of 17 artists, 200×200 pixel patches, K-means in CIE L\*a\*b\*, five colors in quantitative tests. The palettes are sorted and modeled by density estimation, for suggestion and recoloring. `[read]` (Phan), sampling details `[secondary]`
- A CIMAT paper, "A Geometric Approach to Harmonic Color Palette Design" (arXiv 1709.02252), models hue and chroma-lightness as distributions in CIE LCh, with patterns such as lines and triangles. Rated on a 10-point scale in two experiments. It reports that lines with certain angles and distances are preferred. `[read]` (Geom, parts)

### E.7 Pigment space: choosing real pigments and their gamut

**Tan, DiVerdi, Lu, Gingold, "Pigmento"** `[read]` (Pigmento)

- Models a painting as per-pixel mixtures of a small pigment set with Kubelka–Munk absorption and scattering spectra.
- **Inputs:** an RGB image and a user-chosen number of pigments. A prior from measured pigments is used. **Outputs:** pigment coefficients and mixing weights.
- Uses 8 wavelengths. Below 8, color reproduction loses fidelity, and 3 wavelengths distort the gamut.
- Assumes constant thickness, so impasto and thin layers are not captured. Targets acrylic and oil.
- Mixtures of two pigments trace curves in RGB, not straight lines.

**Aharoni-Mack, Shambik, Lischinski (2017)** `[read]` (Aharoni)

- Watercolor. Estimates a pigment palette from a painting by convex hull analysis in the a\*b\* plane, then decomposes it into pigment channels with Kubelka–Munk and a thickness map.
- **Inputs:** image and number of colors. The user may name pure colors and edit the palette.
- The stated aim includes helping choose a palette for a new painting. No user study had been done.

**Sochorová and Jamriška, "Mixbox" (2021)** `[read]` (Mixbox)

- Maps RGB to concentrations of four primaries plus a residual. Defaults: Phthalo Blue, Quinacridone Magenta, Hansa Yellow, Titanium White.
- Primaries are chosen in advance. Replacing phthalo blue with ultramarine changes which blues can be mixed. Adding more than four is left as future work.
- Pigment mixtures do not cover the whole RGB gamut.

**Lu et al., "RealPigment" (2014)** `[read]` (RealPigment)

- Learns compositing from a photo of a color chart, by interpolation or a fitted Kubelka–Munk model.
- Measuring true Kubelka–Munk parameters needs special hardware and fixes the artist to a set of paints.

**Lindemeier et al. (2018)** `[read]` (Lindemeier, abstract)

- Extracts palettes from images and computes mixing recipes from real base paints with Kubelka–Munk, for software and painting machines.

**Berns, Artist Paint Spectral Database** `[read]` (Berns, parts)

- 19 Golden acrylics, including PW6, PBk9, PY184, PY74, PY83, PO20, PO73, PR108, PR254, PV19, PR122, PV23, PB29, PB28, PB36:1, PB15:1, PB15:4, PG7, PG36.
- Kubelka–Munk with Saunderson correction. Paints mixed computationally with white and black give 770 spectra.

**Gamut of a palette by hand**

- MacEvoy: plot each pigment in CIECAM and connect the points. The enclosed area approximates the palette gamut. `[read]` (HP-Mix) He warns elsewhere that real mixing lines curve, so straight edges are approximations. `[read]` (HP-Mix)

No source read gives a method that starts from a subject or mood and selects real oil pigments by computed gamut.

---

## F. Color wheel models

### F.1 RYB, CMY, and perceptual wheels

- The red-yellow-blue wheel comes from 18th century color theory. MacEvoy says such theorists replaced measured relationships with "simplified, symmetrical and idealized color theory icons." `[read]` (HP-Wheel13)
- "A pure red and pure blue paint mix dark, grayed purples, for example, because they have almost no reflectance in common." He argues that magenta and cyan are better subtractive primaries. `[read]` (HP-Mix)
- He also says no primary set can mix every color, because primaries are "always imaginary or imperfect." `[read]` (HP-Mix)
- Golden: manufacturers cannot make perfect primaries of any set. The chosen red, yellow, and blue "can dramatically change the secondary mixture." `[read]` (Golden-Mix)
- Gossett and Chen (2004) built an RYB space for visualization, to match what untrained viewers expect from paint. It is not a paint model. `[read]` (Gossett)
- Mixbox notes that in RGB blue and yellow mix to gray, while paint gives green. `[read]` (Mixbox)
- Itten used twelve hues built from three primaries. `[secondary]` (Cohen-Or describes them as cyan, magenta, and yellow.)
- O'Donovan and colleagues note that Kuler uses an artists' BYR wheel, while COLOURLovers used RGB. The same template rule suggests different colors on each. `[read]` (O'Donovan)
- Perceptual models: Munsell built a sphere of hue, value, and chroma. Modern work uses CIELAB or LCh. `[read]` (Munsell, Tan-Harm)
- OKLCH is reportedly preferred by practitioners for palette tools because it fixes CIELAB problems in blues. No peer-reviewed palette method using OKLCH was read. `[secondary]` (search results)

### F.2 Where real mixtures fall

- "Paint mixing lines are erratic rather than straight in a color wheel. Typically green mixing lines are curved outward." `[read]` (HP-Mix)
- "There is no geometrical figure that can represent paint mixtures with equal accuracy." `[read]` (HP-Mix)
- Substance uncertainty: two paints of the same hue can mix very differently. A paint's wheel position does not predict its mixtures. `[read]` (HP-Mix)
- Red-side mixtures of magenta to yellow can read as browns, tans, and maroons, which seem like new colors. `[read]` (HP-Mix)
- Chroma also changes with dilution, which changes mixing relationships. `[read]` (HP-Mix)
- Mixing complements follow curved paths to dark gray, unlike the straight path of light mixtures. `[read]` (HP-Wheel13)
- His remedy is to use the wheel "as a rough guide — as a compass," then judge by eye. `[read]` (HP-Mix)

### F.3 Complements differ by wheel

- "The mixing complement will often be very different from the visual complement," and even these differ by method and medium. `[read]` (HP-Wheel13)
- "There are many different color wheels, each based on a different plausible definition of complementary colors." `[read]` (HP-Wheel13)
- He says that if painters want a complement framework for design, visual complements matter most, because viewers see only the result. `[read]` (HP-Wheel13)
- Munsell defines complements as points balancing through neutral in hue, value, and chroma. A strong yellow-red is not truly complemented by a weak violet. `[read]` (Munsell)
- Parkhurst defines complements as pairs containing the three primaries in equal strength: red-green, orange-blue, yellow-purple. `[read]` (Parkhurst)
- Schloss and Palmer separate perceptual complements (red-green, yellow-blue) from paint complements (yellow-purple, blue-orange, red-green). `[read]` (Schloss)

---

## Comparison tables

### Table 1. Limited palettes

| Palette | Paints | Codes where given | Count with white | Stated reason |
|---|---|---|---|---|
| Zorn (modern form) | White, yellow ochre, vermilion or cadmium red light, ivory or bone black | PW6 or PW1 | 4 | Few decisions; portraits; value focus |
| Rembrandt-style (Golden) | Ivory black, yellow ochre, earth red, flake white | PBk9, PY43, PR102, PW1 | 4 | Warm muted tones |
| Speed's student pair | Blue-black (plus a little cobalt), Venetian or light red, and white | — | 3 | Learn warm and cool |
| Modern triad (Golden) | Yellow, magenta, phthalo blue, white | PY154, PR122, PB15:3, PW6 | 4 | Clarity and chroma |
| Gamblin three-color | Hansa medium, quinacridone red, phthalo blue, white | — | 4 | Clean secondaries |
| Sargent-style (Golden) | Prussian blue, cadmium red, cadmium yellow light, white | PB27, PR108, PY35, PW4 or PW6 | 4 | Based on analyzed watercolors |
| Artist's primaries (MacEvoy) | Yellow, rose, phthalo blue, phthalo green | PY153, PV19, PB15:3, PG36 | watercolor | Learn four quadrants |
| Split primary (Leland) | Two yellows, two reds, two blues | PY35, PY35, PR108, PV19, PB29, PB15:3 | 6 plus white | Cleaner secondaries (disputed) |
| Secondary (MacEvoy) | Yellow, red-orange, magenta, ultramarine, phthalo blue, phthalo green | PY150, PR108, PR122, PB29, PB15:3, PG36 | 6 plus white | Largest gamut for six |
| Golden mixing set | See A.6 | — | 8 | Widest mixing range |
| Gamblin high key | See A.6 | — | 9 | Bright tints |
| Gamblin landscape | See A.6 | — | 16 | Natural world, modern plus mineral |

### Table 2. Generation and decomposition methods

| Method | Space | Inputs | Main parameters | Evidence |
|---|---|---|---|---|
| Matsuda / Tokumaru | Hue and tone | Color set | 8 hue, 10 tone templates | Questionnaires (secondary) |
| Cohen-Or 2006 | HSV hue | Image | Template, rotation, Gaussian width | Example images |
| Tan harmonization 2018 | CIE LCh | Image or palette | Axis templates, rotation, ±15°, strength | Large user studies, mixed |
| O'Donovan 2011 | RGB, LAB, HSV, CHSV | Five-color theme | 334 features, LASSO-selected | Large rating datasets |
| Schloss and Palmer | NCS/Munsell sampled | Color pairs | Hue difference, lightness contrast | Lab, 48 people |
| Forni 2025 | HSL | Hue pairs | Hue only | Online survey |
| Phan 2017 | CIELAB | Paintings | Patch size, K=5 | Prediction tests |
| Pigmento | KM spectra, 8 bands | RGB image | Pigment count, priors | Reconstruction error |
| Aharoni-Mack 2017 | KM, 3 channels | Watercolor image | Color count, thickness | Examples, no user study |
| Mixbox | KM latent | RGB colors | Four fixed primaries | Comparison with real paint |
| Lindemeier 2018 | KM | Image, base paints | Mixing recipes | Rendered results |
| Gamut masking | Color wheel | Chosen triangle | Corner colors, value steps | Demonstrations |

### Table 3. Do classical rules predict preference?

| Source | Finding |
|---|---|
| O'Donovan 2011 | No evidence that hue templates predict ratings |
| Schloss and Palmer 2011 | Similar hues preferred; little support for complements |
| Tan 2018 | Monochromatic and square beat random; complementary and triad did not, on harmony. Complementary harmonization was preferred to originals on palettes |
| Forni 2025 | Contrast favored on average, but depends on the specific hues |
| Nakauchi 2022 | Painters' own hue arrangements preferred to rotated ones |
| Arnkil 2023 | No objective universal criteria |

---

## Source list

"Full" means the main text was read through. "Part" means selected sections or searched passages. Reference lists and site menus are not counted.

| Key | Source and URL | How much read |
|---|---|---|
| Harrison | B. Harrison, *Landscape Painting* — https://archive.org/details/landscapepaintin00harr_0 | Part |
| DrawPaint | D. Scott, The Zorn Palette — https://drawpaintacademy.com/zorn-palette/ | Full (article) |
| NatPig-Zorn | https://www.naturalpigments.com/artist-materials/zorn-palette-four-colors and /zorn-palette-in-self-portraits | Not reached (search snippets only) |
| Golden-Limited | https://justpaint.org/limited-palettes-a-color-mixing-approach/ | Full |
| Golden-Mix | https://www.goldenpaints.com/artist_mixguide | Part |
| Golden-8 | https://goldenartistcolors.com/resources/color-mixing-with-8-curated-acrylic-colors | Part |
| (Golden strong colors) | https://goldenartistcolors.com/resources/strong-and-weak-colors | Full, little used |
| Gamblin-Land | https://gamblincolors.com/color-palettes/landscape-palette/ | Full |
| Gamblin-High | https://gamblincolors.com/color-palettes/basic-high-key-palette/ | Full |
| Gamblin-Exp | https://gamblincolors.com/experiencecolor/ | Full (index page) |
| Gamblin-White | https://gamblincolors.com/getting-the-white-right-by-robert-gamblin/ | Full |
| Gamblin-QA | https://gamblincolors.com/wp-content/uploads/2018/01/SavvyPainter-Gamblin-ColorEpisode.pdf | Part |
| WN-White | https://eu.winsornewton.com/blogs/masterclass/mixing-white-vs-titanium-white | Full |
| Harding | https://michaelharding.co.uk/best-paint-for-student-artists | Not reached (text did not load) |
| Speed | H. Speed, *The Science and Practice of Oil Painting* — https://archive.org/details/sciencepracticeo0000haro | Part |
| Parkhurst | D. B. Parkhurst, *The Painter in Oil* — https://www.gutenberg.org/ebooks/30877 | Part |
| Munsell | A. H. Munsell, *A Color Notation* — https://www.gutenberg.org/ebooks/26054 | Part (balance and harmony chapters) |
| Dow | A. W. Dow, *Composition* — https://www.gutenberg.org/ebooks/45410 | Part |
| HP-Mix | http://www.handprint.com/HP/WCL/color14.html | Full |
| HP-Neutrals | http://www.handprint.com/HP/WCL/tech17.html | Full |
| HP-2nd | http://www.handprint.com/HP/WCL/palette4e.html | Full |
| HP-4 | http://www.handprint.com/HP/WCL/palette4d.html | Full |
| HP-Wheel13 | http://www.handprint.com/HP/WCL/color13.html and color16.html | Part |
| HP-Pigment | http://www.handprint.com/HP/WCL/pigmt3.html | Part |
| HP-Green | http://www.handprint.com/HP/WCL/tech34.html | Part |
| HP-Temp | http://www.handprint.com/HP/WCL/color12.html | Part |
| HP-Harmony | http://www.handprint.com/HP/WCL/tech13.html | Part |
| Gurney-1 to 3 | https://gurneyjourney.blogspot.com/2011/09/part-1-gamut-masking-method.html (and part-2, part-3) | Full |
| Gurney-Premix | https://gurneyjourney.blogspot.com/2024/02/premixing-color-gamuts-in-oil-paint.html | Full |
| Fussell | Realism Today, 10 ways to avoid muddy color — https://realismtoday.com/oil-painting-lesson-10-ways-to-avoid-muddy-color-mixing/ | Full |
| MacDonald | https://www.outdoorpainter.com/how-to-paint-landscapes-value-keys/ | Full |
| MITRA | https://www.artcons.udel.edu/mitra/forums/question?QID=750 | Not reached (search snippet) |
| Cohen-Or | https://www.microsoft.com/en-us/research/wp-content/uploads/2006/07/harmonization.pdf | Part |
| O'Donovan | https://www.dgp.toronto.edu/~donovan/color/colorcomp.pdf | Part (large) |
| Tan-Harm | https://arxiv.org/pdf/1804.01225 | Part |
| Schloss | https://palmerlab.berkeley.edu/pdf/Schloss&Palmer(2011).pdf | Part |
| Forni | https://arxiv.org/pdf/2508.15777 | Part |
| Nakauchi | https://www.nature.com/articles/s41598-022-08365-z | Part |
| Geom | https://arxiv.org/pdf/1709.02252 | Part |
| Phan | https://arxiv.org/pdf/1703.06003 | Part |
| Pigmento | https://arxiv.org/pdf/1707.08323 | Part |
| Aharoni | https://www.cs.huji.ac.il/~danix/publications/Recoloring-NPAR17.pdf | Part |
| Mixbox | https://scrtwpns.com/mixbox.pdf | Part |
| RealPigment | https://gfx.cs.princeton.edu/pubs/Lu_2014_RPC/realpig.pdf | Part |
| Lindemeier | https://graphics.uni-konstanz.de/publikationen/Lindemeier2018PainterlyLimitedPalette/index.html | Abstract only |
| Berns | https://www.rit.edu/science/sites/rit.edu.science/files/2019-03/ArtistSpectralDatabase.pdf | Part |
| Gossett | http://vis.computer.org/vis2004/DVD/infovis/papers/gossett.pdf | Part (introduction) |
| Arnkil | https://aaltodoc.aalto.fi/items/261573ff-b4d6-4ccd-b48d-a43846c14fd3/full | Abstract only |

---

## Not found or not accessible

### Refused or blocked

- Natural Pigments Zorn pages: HTTP 403.
- Jackson's Art Zorn page: HTTP 403.
- Munsell.com article on mud and complements: HTTP 403.
- Core.ac.uk copy of an Ou and Luo related paper: HTTP 403.
- Aalto PDF of Arnkil and Schwarz: HTTP 403. Only the repository abstract was read.
- RIHA Journal article by Jansson on Zorn: an anti-bot challenge page. It was not bypassed.
- Carlson, *Guide to Landscape Painting*: the Internet Archive copies are access-restricted lending copies. Not read.

### Missing or failed pages

- Handprint tech40 and tech15b: not found.
- A Just Paint article on color subtleties and one on tinting strength: not found at the addresses tried.
- A Gamblin article on mineral and modern pigments: not found at the address tried.
- A Winsor & Newton limited palette guide: not found at the address tried.
- Michael Harding guide pages: only site menus loaded.

### Not read

- Matsuda (1995), Tokumaru et al. (2002): originals not read.
- Itten, *The Art of Color*; Chevreul's original; Payne; Schmid, *Alla Prima*: not read.
- Jansson, *Zorn's Studio* (2023): not read. No technical study of Zorn was read directly.
- Ou and Luo (2006) journal article; Westland et al. (2007): not read.
- The National Gallery *Art in the Making: Rembrandt*: not read.

### Searches that returned nothing useful

- "Gamblin limited palette recommendation beginners split primary" — no official beginner pigment list.
- "Color strings premixing ... Reilly ... Carder premix" — nothing on Carder's method.
- "Carlson ... Denman Ross ... set palette values" — nothing on Ross.
- "60-30-10 ... origin evidence painting color composition" — no painting origin or test.
- "Ultramarine blue and cadmium yellow make dull olive green why" — no physical explanation for this pair.
- "Kubelka-Munk gamut limited palette ... oil paints ... Berns" — no oil-paint palette gamut study.
- "OKLCH or CIELAB algorithmic palette generation method paper" — mostly blogs and tool pages.
- "Extracting color palettes from paintings ... art history" — no study comparing palettes across periods or schools.

### Claims with no source read

- Ultramarine plus cadmium yellow specifically gives a dull green: commonly asserted; no source read.
- A study testing whether fewer pigments per mix gives cleaner color: none found.
- Evidence that dominant/subordinate/accent proportions affect preference: none found.
- Evidence comparing 2-, 3-, and 5-value plans: none found.
