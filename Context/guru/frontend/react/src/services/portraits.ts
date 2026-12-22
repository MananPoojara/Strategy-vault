/** Authors with a clearly identified public photo: img/gurus/<id>.jpg, each with its source page in img/gurus/SOURCES.md.
 *  Everyone else gets a name plate, never a stand-in picture. */
const FILES = new Set(`
  appel asinghal bandy bdormeier bernstein bigalow bollinger busby
  bwilliams chande chughes clayburg cooper covel crabel darvas
  demark ehlers elder faber fabozzi fontanills gunn guppy
  hirsch jcarter katz kaufman kestner landry lebeau lien
  livermore lwilliams merriman minervini momentum murphy nison oneil
  p-amine-bouchentouf p-andrew-abraham p-andrew-lo p-ann-logue p-anthony-scaramucci p-ari-kiev p-ashraf-laidi p-aswath-damodaran
  p-bernie-schaeffer p-brett-steenbarger p-brian-shannon p-charles-biderman p-charles-brandes p-charles-goodhart p-charles-mizrahi p-cynthia-kase
  p-daniel-passarelli p-daniel-strachman p-david-dreman p-david-keller p-edward-thorp p-edwin-elton p-edwin-lefevre p-euan-sinclair
  p-frank-reilly p-frederic-mishkin p-george-kleinman p-george-soros p-gregory-weldon p-j-steidlmayer p-james-bianco p-janet-lowe
  p-jeffrey-hirsch p-jeremy-siegel p-joel-greenblatt p-john-bogle p-john-jagerson p-john-mauldin p-john-netto p-jon-najarian
  p-joseph-calandro p-keith-brown p-laurence-jacobs p-laurence-mcmillan p-marc-levinson p-mark-douglas p-mark-mobius p-mark-ritchie
  p-mark-wolfinger p-markus-heitkoetter p-martin-fridson p-marvin-appel p-michael-kahn p-michael-piper p-michael-sincere p-nancy-tengler
  p-pat-dorsey p-paul-mladjenovic p-peter-bernstein p-peter-brandt p-philip-fisher p-rachel-ziemba p-raghee-horner p-richard-bensignor
  p-robert-balan p-robert-prechter p-robin-griffiths p-ruth-roosevelt p-scott-irwin p-sheldon-natenberg p-steven-burns p-steven-sjuggerud
  p-teeka-tiwari p-thomas-gentile p-todd-gordon p-toni-turner pnavarro poulos primo pring
  pruitt quant radge ralevy raschke rteo ruggiero scart
  schlossberg schwager seasonal sperandeo stovall swingstk tharp thomsett
  timers weissman wilcox wilder wyckoff
`.trim().split(/\s+/));
/** A second card for the same person uses the first card's photo. */
const SAME: Record<string, string> = {
  "jbscft": "bernstein",
  "p-boris-schlossberg": "schlossberg",
  "p-buff-dormeier": "bdormeier",
  "p-charles-lebeau": "lebeau",
  "p-cole-wilcox": "wilcox",
  "p-frank-fabozzi": "fabozzi",
  "p-gary-antonacci": "momentum",
  "p-geoff-bysshe": "quant",
  "p-george-fontanills": "fontanills",
  "p-george-pruitt": "pruitt",
  "p-jack-schwager": "schwager",
  "p-jay-kaeppel": "seasonal",
  "p-john-carter": "jcarter",
  "p-john-murphy": "murphy",
  "p-kathy-lien": "lien",
  "p-martin-pring": "pring",
  "p-martin-zweig": "timers",
  "p-michael-covel": "covel",
  "p-michael-thomsett": "thomsett",
  "p-murray-gunn": "gunn",
  "p-richard-wyckoff": "wyckoff",
  "p-steven-bigalow": "bigalow",
  "p-steven-nison": "nison",
  "p-steven-palmquist": "swingstk",
  "p-thomas-busby": "busby",
  "p-victor-sperandeo": "sperandeo",
  "p-william-poulos": "poulos",
};
export function portraitOf(id: string) {
  const file = Object.hasOwn(SAME, id) ? SAME[id] : id;
  return FILES.has(file) ? `img/gurus/${file}.jpg` : "";
}
export const portraitFiles = () => [...FILES];
export const sharedPortraits = () => Object.entries(SAME);
