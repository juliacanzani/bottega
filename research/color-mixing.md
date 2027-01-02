# Color mixing: studio advice, and what holds in this engine

Compiled 2027-01-01. Section 1 summarizes one source suggested by Julia, from
text she supplied; the page itself was not fetched. Section 2 was measured in
engine 0.4.0 and will change when the engine or its pigments do.

## 1. Old Masters Academy, "Basic rules of mixing oil paints"

https://oldmasters.academy/old-masters-academy-art-lessons/basic-rules-of-mixing-oil-paints

A teaching article. It gives no measurements or sources. Its advice:

- Add dark colors to light ones. The other way round takes far more paint.
- Add opaque colors to transparent ones: a little opaque paint changes a
  transparent one, while the reverse takes a lot.
- Keep a mix to two or three colors. More turn muddy, and are said to be less
  stable chemically.
- Try a mix on the canvas with a small stroke, since it can look different
  there than on the palette.
- Use a white palette for work on a white ground and a dark one over dark
  underpainting, because colors look darker against white and lighter against
  dark.
- Intensify a color with glazes. White makes a color milky and opaque; keep it
  for underpainting, which is opaque and cooler, and glaze over that.
- Darken a color with its complement and not with black.

## 2. Measured in engine 0.4.0

Color of a thick layer of each mix, as OKLCh: lightness and chroma times 100.
Pigments come from measured paints since this version; section 3 says how.

**Tint strength.** Lightness of 1 part pigment in N parts titanium white.

| Pigment | Alone | 1:1 | 1:4 | 1:16 | 1:64 |
|---|---|---|---|---|---|
| Phthalo blue | 21 | 36 | 50 | 65 | 77 |
| Ivory black | 22 | 38 | 54 | 70 | 83 |
| Burnt umber | 26 | 49 | 65 | 79 | 88 |
| Ultramarine | 32 | 50 | 62 | 75 | 85 |
| Alizarin crimson | 37 | 55 | 66 | 78 | 87 |
| Burnt sienna | 44 | 60 | 73 | 84 | 91 |
| Cadmium red | 55 | 60 | 67 | 78 | 86 |
| Yellow ochre | 61 | 70 | 79 | 87 | 92 |
| Cadmium yellow | 85 | 86 | 88 | 91 | 94 |

**Darkening a green** (phthalo blue 1, cadmium yellow 8).

| Added | Lightness | Chroma | Hue |
|---|---|---|---|
| Nothing | 64 | 19 | 136 |
| Cadmium red, 1 part | 59 | 17 | 134 |
| Cadmium red, 3 parts | 54 | 13 | 131 |
| Ivory black, 1 part | 60 | 17 | 135 |
| Ivory black, 3 parts | 54 | 15 | 133 |

At like lightness the complement and black dull this green about equally. The
advice against black does not hold here.

**A gray from ultramarine and burnt umber,** in 8 parts white to 1 of
ultramarine: chroma 4 with 1 part umber (a teal gray), 2 with 2 parts, 1 with 3.

**Creams that turn green.** A painter reported it of ochre, white and a little
ultramarine or umber. Umber does not do it: ochre 1, umber 1, white 6 stays a
yellowish cream (CIELAB hue 72). Ultramarine does: with 0.2 parts of it in place
of the umber the hue is 121, a dull green. Fitting ochre more evenly across the
bands does not change that. Ochre and umber alone, without white, come out more
olive (hue 92) than a full-spectrum estimate suggests (65).

**Number of pigments,** in equal parts: cadmium red alone has chroma 18; with
cadmium yellow 17; with ultramarine added 8. What is mixed matters more than how
many.

**Transparency** was judged by eye in engine 0.2.2 and not again since: alizarin
crimson and phthalo blue let the ground glow through; cadmium red and titanium
white mostly cover.

## 3. How the pigments were fitted

Data: [data/michael-harding-oils.json](data/michael-harding-oils.json). Each
masstone is the measured one. Scattering, relative to white, is then the only
unknown, and the measured color of one part in ten by weight fixes it.

One scattering value for all three bands does not work for transparent paints.
Their masstones are close to gray, while their tints are vivid: ultramarine has
a chroma of 17 alone and 65 in a dark tint. The one-tenth mixes then miss by 35
(CIEDE2000) for phthalo blue, 19 for ultramarine and 6 to 9 for most others.
A value per band fixes this within three bands:

| Pigment | One tenth, before | One tenth, now | All tints, now |
|---|---|---|---|
| Phthalo blue (PB15:3) | 14.4 | 4.6 | 5.9 |
| Alizarin crimson | 1.4 | 0.1 | 1.0 |
| Burnt sienna | 11.1 | 0.2 | 1.7 |
| Burnt umber | 5.5 | 0.1 | 1.2 |
| Cadmium red | 10.3 | 0.3 | 0.9 |
| Cadmium yellow | 5.3 | 2.4 | 2.3 |
| Ivory black | 10.6 | 0.1 | 1.9 |
| Quinacridone purple (PV55), added later | not tried | 0.2 | 3.0 |
| Ultramarine | 9.7 | 0.8 | 3.3 |
| Yellow ochre | 7.7 | 0.1 | 1.0 |

"All tints" is the mean distance from each measured tint to the nearest mix the
engine can make, since their shares of paint are not known.

- Phthalo blue and cadmium yellow miss because their colors lie outside sRGB,
  which the three bands cannot show. Their scattering was also held to at most
  5 times that of white; beyond that it grows without improving the match.
- Shares are by weight and the engine mixes by volume. All paints are taken to
  be equally dense, so parts in a painting file are best read as weights.
- Only mixes with white were measured. Mixes between colors are the model's
  guess.
