# Color mixing: studio advice, and what holds in this engine

Compiled 2027-01-01. Section 1 summarizes one source suggested by Julia, from
text she supplied; the page itself was not fetched. Section 2 was measured in
engine 0.2.2 and will change when the engine or its pigments do.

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

## 2. Measured in engine 0.2.2

Color of a thick layer of each mix, as OKLCh: lightness and chroma times 100.

**Tint strength.** Lightness of 1 part pigment in N parts titanium white.

| Pigment | Alone | 1:1 | 1:4 | 1:16 | 1:64 |
|---|---|---|---|---|---|
| Ivory black | 22 | 43 | 59 | 75 | 86 |
| Phthalo blue | 26 | 47 | 62 | 76 | 86 |
| Alizarin crimson | 27 | 51 | 64 | 77 | 87 |
| Burnt umber | 29 | 48 | 64 | 78 | 88 |
| Ultramarine | 31 | 50 | 64 | 78 | 88 |
| Burnt sienna | 43 | 62 | 75 | 86 | 92 |
| Cadmium red | 53 | 59 | 66 | 76 | 85 |
| Yellow ochre | 63 | 77 | 85 | 92 | 95 |
| Cadmium yellow | 80 | 86 | 90 | 94 | 96 |

**Darkening a green** (phthalo blue 1, cadmium yellow 8).

| Added | Lightness | Chroma | Hue |
|---|---|---|---|
| Nothing | 54 | 13 | 138 |
| Cadmium red, 1 part | 43 | 7 | 124 |
| Cadmium red, 3 parts | 38 | 4 | 82 |
| Ivory black, 1 part | 47 | 10 | 136 |
| Ivory black, 3 parts | 40 | 7 | 132 |

At like lightness the complement and black dull this green about equally; the
complement also turns it toward brown. The advice against black does not hold
here.

**Number of pigments,** in equal parts: cadmium red alone has chroma 20; with
cadmium yellow 20; with ultramarine added 4; with all of burnt sienna, phthalo
blue and alizarin added 1. What is mixed matters more than how many.

**Transparency,** by eye from thin strokes over five grounds: alizarin crimson
and phthalo blue let the ground glow through; cadmium red and titanium white
mostly cover. Glazing therefore works already, over paint that counts as dry.
