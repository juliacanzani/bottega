# Pigment data sources: research notes

Compiled 2027-01-01. A neutral collection of what exists as measured or
published data on artists' paints that a Kubelka–Munk color model could use:
what each source holds, under what terms, and how far it was read. No plan
and no recommendations.

## How to read these notes

- `[read]`: seen in the source's own text, files or repository.
- `[read, via fetch]`: read through a page-fetching tool's extract.
- `[secondary]`: from a search summary or from another project's description
  of the source.
- `[read, supplied]`: read from a saved copy of a page supplied to us.
- `[not reached]`: the source could not be opened; the reason is given.

Three kinds of data appear, and they are not interchangeable:

| Kind | What it is | What it supports |
|---|---|---|
| Display color | One RGB, hex or Lab value per paint | The look of the paint at full strength only |
| Reflectance spectrum | Reflected light per wavelength for a swatch | Color under any light; mixing only after a model is fitted |
| K and S spectra | Absorption and scattering per wavelength per paint | Mixing and layering directly, by Kubelka–Munk |

---

## 1. Sources with K and S, or from which K and S can be fitted

### 1.1 RIT Artist Paint Spectral Database (Berns)

R. S. Berns, "Artist Paint Spectral Database", Rochester Institute of
Technology, Studio for Scientific Imaging and Archiving of Cultural Heritage;
listed on the studio's page as "IS&T Color and Imaging Conference, submitted
(2016)". Paper: https://www.rit.edu/science/sites/rit.edu.science/files/2019-03/ArtistSpectralDatabase.pdf

Read: the four-page paper in full (text; figures not viewed). The spreadsheet
was not reached.

- Nineteen Golden Artist Colors Heavy Body acrylic dispersion paints. `[read]`
  Titanium White PW6; Bone Black PBk9; Bismuth Vanadate Yellow PY184; Hansa
  Yellow Opaque PY74; Diarylide Yellow PY83; C.P. Cadmium Orange PO20; Pyrrole
  Orange PO73; C.P. Cadmium Red Light PR108; Pyrrole Red PR254; Quinacridone
  Red PV19; Quinacridone Magenta PR122; Dioxazine Purple PV23; Ultramarine
  Blue PB29; Cobalt Blue PB28; Cerulean Blue, Chromium PB36:1; Phthalo Blue
  (Red Shade) PB15:1; Phthalo Blue (Green Shade) PB15:4; Phthalo Green (Blue
  Shade) PG7; Phthalo Green (Yellow Shade) PG36.
- Acrylics were chosen "because of their quick drying times, ease of cleanup
  being water-based, and level of opacity". `[read]`
- Samples: drawn down on Leneta Form 3B opacity charts with a 0.006 inch bar,
  repeated thicker where needed to reach opacity. Each paint was also mixed
  with white by weight (scale precision 0.005 g). `[read]`
- Measurement: Macbeth MS7000 integrating sphere spectrophotometer, total
  hemispherical reflectance with the specular component included, four
  readings averaged, "from 380 – 750 nm in 10 nm increments". `[read]`
- Model: the opaque form of Kubelka–Munk. Each paint was characterized "by
  calculating absorption and scattering spectra using the masstone-tint
  method": the paint from the tube and one mixture with white at known
  concentration. `[read]`
- Surface correction: modified Saunderson equations with K1 = 0.03, K2 = 0.65
  and an instrument constant of 1.0. Setting the instrument constant to 0
  varnishes a mixture computationally; this "was verified experimentally using
  Pyrrole Orange and Golden MSA glossy varnish". `[read]`
- The database: each chromatic paint mixed computationally with white and
  with black, 39 spectra per color, plus three extra two-paint hue mixtures;
  "23 hues and one gray scale with 770 unique spectra". `[read]`
- Principal components: three eigenvectors carry 97.5% of the variance and
  five carry 99.5%; "Five eigenvectors were necessary to reconstruct the mean
  with reasonable performance." `[read]`
- Tints and tones shift in hue, "particularly the yellows, oranges, reds, and
  magentas". `[read]`
- Availability: "The spectral, colorimetric, absorption and scattering, and
  eigenvector data will be available for downloading in a spreadsheet."
  `[read]` The studio page links a spreadsheet named
  `Final_artist_database.xlsx` `[read, via fetch]`; on 2027-01-01 that link
  returned a general laboratory web page, not the file. An Internet Archive
  copy from August 2019 is listed but the request was rate-limited.
  `[not reached]`
- Terms: no license statement in the paper. `[read]` None was seen on the
  studio page for the data. `[read, via fetch]` Another project's notice says
  its use of this data is "with the kind permission of Prof. Roy S. Berns",
  that the data "is not placed under" an open license, and that others
  "should obtain their own permission". `[read]` (pigment-km; see 3.1)
- A later publication is cited by that project: Berns 2022, "An Artist Acrylic
  Paint Spectral, Colorimetric, and Image Dataset", IS&T Archiving
  Conference. Not read.
- The same studio page lists a "2-KM Color matcher" spreadsheet described as
  using Gamblin Conservation Colors as its optical database, and a paper by
  Berns and Mohammadi on single- and two-constant Kubelka–Munk.
  `[read, via fetch]` Both links returned a not-found page on 2027-01-01.
  `[not reached]`
- The studio page says of its software that it is "available for
  noncommercial, educational, scholarly, and/or charitable purposes only".
  `[read, via fetch]` Whether that wording is meant to cover the data files
  is not stated.

### 1.2 Okumura 2005 thesis archive (RIT)

Y. Okumura, "Developing a Spectral and Colorimetric Database of Artist Paint
Materials", Munsell Color Science Laboratory, RIT; the archive's guide is
dated 2005-09-08. Linked from the studio page as the thesis CD:
http://www.rit-mcsl.org/StudentResearch/paint_research.zip (5.7 MB).

Read: the archive's guide file; the measured reflectance text files by
header and sample names; one of the six fitted-data files opened and its
structure and sample values inspected; the recipe spreadsheet by sheet. The
thesis itself was not read. All `[read]`.

- Paints: Golden Artist Colors Matte Fluid acrylics. The guide refers to "the
  list of 26 GOLDEN matte fluid acrylic paints".
- Measured reflectance: text files from a GretagMacbeth Color-Eye XTH, 40
  values per sample, with the specular component included and excluded, for
  unvarnished and varnished samples.
- Sample names in the reflectance file, in order: titanium white, zinc white,
  carbon black, cobalt blue, chromium oxide green, quinacridone magenta,
  diarylide yellow, phthalo blue (green shade), Hansa yellow opaque, red
  oxide, phthalo green (blue shade), pyrrole red, yellow ochre, ultramarine
  blue, dioxazine purple, green gold, cerulean blue, titan buff, quinacridone
  crimson, raw umber, burnt sienna, burnt umber, Jenkins green, anthraquinone
  blue, permanent green light, naphthol red medium, raw sienna, Payne's gray,
  turquoise, Hansa yellow medium.
- Each chromatic paint has a tint ladder with titanium white: five to seven
  mixtures per paint in the reflectance file.
- Recipe spreadsheet: concentrations by weight for each tint ladder, recipes
  for secondary mixtures, and specular gloss readings for unvarnished and
  varnished paints.
- Fitted data ("Unit k & Unit s (Optimized)"): six MATLAB files; the guide
  describes them as results of local and global optimization. The one opened
  holds, for 26
  paints, a 2 × 40 table of absorption and scattering per unit concentration
  at 360–750 nm in 10 nm steps; the same for the white, with white's
  scattering fixed at 1 at every wavelength; two surface-correction constants
  (0.031 and 0.606); measured and estimated values for every ladder step; and
  color-difference and root-mean-square errors per step.
- The 26 paints are not named inside the fitted-data file. The ladder lengths
  stored there (8, 6, 6, 7, 7, 7, 6, 6, 7, 7, then 6 throughout) match the
  reflectance file's order starting at carbon black, which would make the
  four paints at the end of that list the ones left out of the count of 26
  or held elsewhere. This mapping is an inference from ladder lengths, not
  confirmed by the thesis.
- The differences among the six fitted files were not examined.
- The archive also holds MATLAB code for a paint gamut simulator, which was
  not read.
- Terms: none stated in the guide file. See the studio page's wording on its
  software under 1.1.

### 1.3 Shahmirzadi, Babaei and Seidel 2020: oil and watercolor swatches

A. Asadi Shahmirzadi, V. Babaei, H.-P. Seidel, "A Multispectral Dataset of Oil
and Watercolor Paints", IS&T Electronic Imaging, Material Appearance, 2020.
https://library.imaging.org/ei/articles/32/5/art00007

Read: nothing directly. The publisher's page timed out, an open copy refused
the request, and an archived copy did not decode. Everything below is
`[secondary]`, from search summaries.

- 286 swatches made from 8 tubes of Old Holland oil paints in different
  combinations, and 397 swatches from 9 tubes of Schmincke watercolors.
- "The ratio of paints in each mixture is also published."
- Measured with a sphere spectrophotometer, named in one summary as an X-Rite
  Color i7; one summary gives 400–700 nm at 10 nm.
- The paper is reported to be under Creative Commons Attribution 4.0. Another
  project states it uses the oil data "under CC BY 4.0 with attribution"
  (pigment-km).
- The abstract page is reported to say the data will be on the Max Planck
  Institute group's site and the first author's site. The group's current
  home page was opened and shows no link to it; the author's site did not
  resolve. Download location: not confirmed.
- Which eight oil paints, how swatches were made, whether layers were opaque,
  and whether K and S were fitted: not known.

### 1.4 Mixbox and spectral.js

Covered in [fluid.md](fluid.md) as mixing models. Noted here because both
embed pigment or primary data inside the model and do not publish per-paint K
and S for named tube paints.

---

## 2. Reflectance only

### 2.1 NTNU "Hyperspectral Pigments" (Deborah 2022)

https://zenodo.org/records/5592485 — Hilda Deborah, Norwegian University of
Science and Technology. Published 2022-07-01. All `[read, via fetch]` unless
marked.

- License: "Creative Commons Attribution 4.0 International".
- "Hyperspectral dataset made of individual pigment patches, useful for the
  quality evaluation or validation of spectral image processing algorithms".
- Files: 16 archives of 1.2 to 3.4 GB named by pigment family, 39.4 GB in
  all; a pigment list spreadsheet (94 kB); and two spectral libraries, of
  averages and of medians (about 1.2 MB each).
- 195 pigment patches from Kremer color charts, 400 to 1000 nm; spectral
  libraries covering 327 unique pigments. `[secondary]`
- Binder, substrate and wavelength step: not stated on the record page. The
  small files were not opened.

### 2.2 Oslo national museum hyperspectral library (2024)

https://zenodo.org/records/13359559 — all `[secondary]`.

- Reference canvases painted in 2021 with tube paints in linseed oil from the
  Old Holland Classic Oil Colour series, imaged in visible, near and
  short-wave infrared, with infrared spectroscopy files. About 45 GB.
- No K and S. License not checked.

### 2.3 artistpigments.org

https://artistpigments.org — the site sits behind a browser check and could
not be fetched. Read from saved copies of four pages: one oil paint's page
(Michael Harding No. 108 Lemon Yellow), the Swatches page, the Methodology
page, and a filter panel. All `[read, supplied]`.

- Terms, from the page footer: "content on this site (except as otherwise
  noted) is licensed under CC BY-NC 4.0".
- Scale: the Swatches page counts 21,317 art products with color data and
  4,854 gradient swatches. Color data comes from three kinds of source, which
  the site's filter separates: its own handmade samples, official painted
  color charts, and figures from manufacturers.
- Oils: the Michael Harding Artists Oil range, 141 paints, from "Paint
  samples courtesy of Michael Harding".
- How a sample is made: a masstone swatch, "ideally handmade and as opaque
  and even as possible", applied by palette knife. For oil, acrylic and
  gouache the support is Fabriano Tela oil paper, 300 gsm, measured by the
  site at L 93.25, a 0.58, b 1.89.
- Instruments: X-Rite i1Pro 3, 380–730 nm, 45°/0° geometry, M1 and M2
  conditions; earlier samples with a Nix Spectro 2, 400–700 nm; a CHNSpec
  DS-620 sphere instrument for fluorescent colors. Color values are reported
  for D50 and the 2° observer.
- What a paint page shows: Lab and sRGB values for the masstone, and a
  spectral reflectance curve drawn as a chart of about 36 points. Whether the
  curve's numbers can be downloaded was not seen.
- Tints: the oil page carries a "digital gradient swatch based on real
  tints". The Methodology page describes tinting for a section called
  Explore Acrylics, where "smoothed Tinting paths and strips are calculated
  in Lab from measurements on real-life handmade tinted samples", and says
  "In our Tinting reports, all measurement data are available with original
  datapoints" together with "the spectral curves of samples". No tinting
  report was seen. The ratio of paint to white, which white is used, and
  whether oils have measured tints: not known.
- The site's own color mixer uses Mixbox and Spectral.js, and its Munsell
  tool uses the RIT renotation file (5.1). No K and S values are published
  in what was read.

Read later the same day, signed in through a browser, for twelve Michael
Harding oils: ten colors, and two titanium whites. All `[read]`. The values
are saved in [data/michael-harding-oils.json](data/michael-harding-oils.json).

- Signed in, a paint's page carries its masstone reflectance as 31 numbers.
  The wavelengths are not labeled in the page; 400–700 nm in 10 nm steps
  would fit the count and is not confirmed.
- Each of the ten colors has a tinting report. Tints are made with the same
  range's 101 Titanium White No.1 (Safflower Oil), on the same paper, with
  the same instrument.
- A tinting report gives the Lab values of the painted tint samples, between
  6 and 14 per paint for these ten, and a smoothed path calculated from them.
- One ratio is marked per paint: the lightness reached at one tenth paint by
  weight. No ratio is given for the other samples.
- Reflectance spectra for the tint samples were not found on the pages the
  site links to.
- The site's spectral mixer describes itself as "using the paints' spectral
  curves, measured on masstone to predict the mixing path, assuming the
  paints were opaque". Seven of the ten colors read are listed by the site
  as transparent and one as semi-transparent.
- How many of the 141 oils have a tinting report was not counted.
- An eleventh color, 322 Quinacridone Purple (PV55), was read on 2027-01-02 from
  saved copies of its page and its tinting report: 11 tint samples. `[read, supplied]`

### 2.4 RIT Artist Paint Target report (Berns 2014)

R. S. Berns, "Artist Paint Target (APT): A Tool for Verifying Camera
Performance", technical report, June 2014, with a data spreadsheet; both
linked from the RIT studio page. Read: the report's opening pages and the
spreadsheet's first rows. `[read]`

- A 24-patch color target made by hand from Golden Matte Fluid acrylics,
  applied to paper with a drawdown bar.
- The spreadsheet gives Lab values and a reflectance spectrum per patch from
  380 nm in 10 nm steps, measured with an X-Rite i1 instrument.
- The patches are mixtures; whether the report gives their recipes was not
  checked.

---

## 3. Code repositories

### 3.1 pigment-km (meatsquirk)

https://github.com/meatsquirk/pigment-km — read: README, notice file, data
module specification, file list. All `[read]`.

- A Dart library for two-constant Kubelka–Munk mixing with the Saunderson
  correction, on a grid of 400–700 nm at 10 nm (31 values). Code under MIT.
- "Status: early development." On 2027-01-01 the repository held
  specifications and no data files; every data phase was marked to do.
- Its plan: acrylic K and S taken ready-made from the RIT database; oil K and
  S "fit from mixtures" in the Shahmirzadi dataset, by least squares across
  tints with white's scattering fixed at 1.
- Its notice separates terms: RIT data by personal permission, not open; the
  oil dataset under CC BY 4.0.
- It points to https://artistpigments.org/methodology as "the authoritative
  dataset description". That page is covered in 2.3.

### 3.2 ArtistAssistApp (eugene-khyst)

https://github.com/eugene-khyst/artistassistapp — read: README in part, file
list, one source file by keyword. All `[read]`.

- License: GNU Affero General Public License v3.0.
- "A perceptually calibrated spectral paint-mixing model based on
  Kubelka-Munk theory, with an independent reflectance reconstruction adapted
  from Scott Allen Burns's formulation".
- A color definition in the code carries a hex value, a reflectance, k, s,
  opacity and warmth. The paint data itself was not found in the repository:
  no large data file is present.
- The reflectance is described as reconstructed, which suggests it is derived
  from a display color and not measured; this was not confirmed in the code.

### 3.3 LYGIA pigment palettes (Gonzalez Vivo)

https://github.com/patriciogonzalezvivo/lygia, folder `color/palette/pigments`
— read: the folder listing, the license and one palette file. All `[read]`.

- Seven files of display colors: Gamblin oil, Rembrandt oil, Winsor & Newton
  oil, acrylic and gouache, Golden acrylic, Liquitex acrylic.
- One RGB triple per paint, for example Gamblin Ultramarine Blue as
  (0.173, 0.173, 0.231) and Cadmium Red as (0.776, 0.208, 0.227).
- The Gamblin file states it is "Based on
  https://sensuallogic.com/artistcolordata".
- License: Prosperity Public License 3.0.0 (noncommercial use free;
  commercial use after a thirty-day trial needs the separate Patron License).

### 3.4 Colour - Datasets (colour-science)

https://github.com/colour-science/colour-datasets — read: README in part and
the list of loader files. `[read]`

- BSD 3-Clause. Loads published color-science datasets by record number.
- Its README notes that some datasets carry an "Other (Not Open)" license.
- Loaders present, by file name: Asano 2015, Brendel 2020, Dyer 2017, Ebner
  1998, Hung 1995, Jakob 2019, Jiang 2013, Karge 2015, Kuopio, Labsphere 2019,
  Luo 1997, Luo 1999, Solomotav 2023, Winquist 2022, X-Rite 2016, Zhao 2009.
  None was opened. None is named for artists' paints.

### 3.5 Munsell and Kubelka-Munk Toolbox (Centore)

http://www.munsellcolourscienceforpainters.com/MunsellAndKubelkaMunkToolbox/MunsellAndKubelkaMunkToolbox.html
— read: the page's text. `[read]` Found through the awesome-colour list
(https://github.com/colour-science/awesome-colour), which holds no other
entry for artists' paint data.

- "A set of open-source Octave/MATLAB routines" by Paul Centore, dated 2017.
- Its Kubelka–Munk routines estimate concentrations in a mixture from known
  K and S; estimate "both the concentrations of colorants in mixtures, and
  the K's and S's for the colorants"; compute a mixture's reflectance from
  known K and S; and compute the share of light reflected at a paint film's
  surface.
- No paint data was seen on the page. The license text was not read.

---

## 4. Named to us but not found or not confirmed

A list of sources was supplied without links. These could not be matched:

- A Python repository of "calibrated hyperspectral scans" of historical and
  Kremer pigments: no GitHub repository found. The NTNU record (2.1) fits the
  description of the data but is not a code repository.
- "Palette Lab (Color-Mix)", 250+ pigments by Colour Index code: not found.
- A "Pigment Database Scraper" with `pigments.json`: not found.
- "Artist Pigments Database": matched to artistpigments.org; see 2.3.
- "SensualLogic Artist Colour Data": cited by LYGIA as its source; the site
  was not opened, and a web search returned nothing for it.
- "ColorWheel Artist Pigment Finder": not searched for beyond the above.

Also surfaced, not read: Zsolt Kovacs's "Color Mixing Tools"
(https://zsolt-kovacs.unibs.it/colormixingtools), reported to include
spectral ramps for Winsor & Newton ranges and Rembrandt oil masstones.

---

## 5. Reference data that is not about paints

### 5.1 RIT Munsell Color Science Laboratory educational resources

https://www.rit.edu/science/munsell-color-science-lab-educational-resources
— read: the page's list of files. `[read, via fetch]` No file was opened.

- Munsell renotation data in three files (all colors, real colors only, and
  the 1929 set), with sRGB and CIELAB versions.
- Standard observer and illuminant tables, ColorChecker reflectance spectra,
  Pointer's gamut of real surface colors, and instrument databases.
- The files are offered "as is".
- No absorption or scattering data for artists' paints is on this page.

---

## Comparison

| Source | Medium | Data kind | Paints | Wavelengths | Terms | Read |
|---|---|---|---|---|---|---|
| RIT database | Acrylic (Golden) | K and S, plus 770 spectra | 19 | 380–750 nm, 10 nm | No license stated; one project reports personal permission was needed | Paper in full; data not reached |
| Okumura archive | Acrylic (Golden Matte Fluid) | K and S, plus measured tint ladders and recipes | 26 fitted | 360–750 nm, 10 nm | None stated in the archive | Files opened; thesis not read |
| Shahmirzadi et al. | Oil (Old Holland), watercolor | Reflectance of mixtures with ratios | 8 oil, 9 watercolor | Reported 400–700 nm, 10 nm | Reported CC BY 4.0 | Not reached |
| artistpigments.org | Oil (Michael Harding) and many others | Masstone Lab and reflectance; tint samples as Lab with one ratio marked | 141 oils | 31 values, unlabeled | CC BY-NC 4.0 | Four saved pages; twelve paints signed in |
| NTNU pigments | Pigment charts (Kremer) | Reflectance | 327 in library | 400–1000 nm | CC BY 4.0 | Record page |
| Oslo library | Oil (Old Holland) | Hyperspectral images | Not known | Visible to short-wave infrared | Not checked | Search summary |
| LYGIA palettes | Oil, acrylic, gouache | Display color | Seven product lines | None | Noncommercial | Files |
| ArtistAssistApp | Many | Model fields; data not found | Not known | Not known | AGPL 3.0 | Part |

## Not found or not accessible

- The RIT spreadsheet for the 19 Heavy Body paints, so those K and S values
  were not seen.
- The text of Shahmirzadi et al. 2020 and the location of its data files.
- Any set of K and S spectra for artists' oil paints.
- The text of Okumura's thesis, which would confirm which paint each fitted
  table belongs to and how the six fitted files differ.
- On artistpigments.org: reflectance spectra for the tint samples, and the
  paint-to-white ratio of each sample beyond the one marked.
- Berns 2022; Berns and Mohammadi on single- and two-constant Kubelka–Munk;
  the Gamblin Conservation Colors color matcher.
- sensuallogic.com.
