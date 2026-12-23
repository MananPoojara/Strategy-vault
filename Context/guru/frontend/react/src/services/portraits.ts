/** Authors with a clearly identified public photo: img/gurus/<id>.jpg, each with its source page in img/gurus/SOURCES.md.
 *  Everyone else gets a name plate, never a stand-in picture. */
const FILES = new Set(`
  andrews appel arms asinghal augen babcock bandy bdormeier bernstein bigalow bollinger boucher busby bwilliams carney chande
  chughes clayburg collins cooper covel crabel darvas dbowden demark deporre duffy ehlers elder faber fabozzi fishermark
  fontanills forman gmorris gregoriou gujral gunn guppy hartle hirsch jaekle jbmarwood jcarter jcorona jdicks jduarte jobman
  joshaughnessy katsanos katz kaufman kennedy kestner kyuan landry lbernut lebeau lien linton livermore lwilliams mbryant mccall
  mcdonald meissner merriman minervini mmcrae momentum mshipman msoberman mta murphy nison oneil p-amine-bouchentouf
  p-andrew-abraham p-andrew-lo p-ann-logue p-anthony-scaramucci p-ari-kiev p-ashraf-laidi p-aswath-damodaran p-benjamin-stein
  p-bernie-schaeffer p-brett-steenbarger p-brian-shannon p-carol-alexander p-charles-biderman p-charles-brandes p-charles-goodhart
  p-charles-mizrahi p-clemen-chiang p-cynthia-kase p-daniel-passarelli p-daniel-strachman p-david-dreman p-david-keller
  p-edward-thorp p-edwin-elton p-edwin-lefevre p-euan-sinclair p-eugene-fama p-frank-reilly p-frederic-mishkin p-george-kleinman
  p-george-soros p-gregory-weldon p-hendrik-houthakker p-iftekhar-hasan p-j-steidlmayer p-james-bianco p-janet-lowe
  p-jeffrey-hirsch p-jeremy-siegel p-joel-greenblatt p-john-bogle p-john-jagerson p-john-mauldin p-john-netto p-jon-najarian
  p-joseph-calandro p-keith-brown p-laurence-jacobs p-laurence-mcmillan p-marc-levinson p-mark-douglas p-mark-mobius
  p-mark-ritchie p-mark-wolfinger p-markus-heitkoetter p-martin-fridson p-marvin-appel p-michael-kahn p-michael-piper
  p-michael-sincere p-nancy-tengler p-pat-dorsey p-paul-mladjenovic p-paul-wilmott p-peter-bernstein p-peter-brandt
  p-philip-fisher p-rachel-ziemba p-raghee-horner p-rene-stulz p-richard-bensignor p-robert-balan p-robert-prechter
  p-robin-griffiths p-ruth-roosevelt p-scott-irwin p-sheldon-natenberg p-steven-burns p-steven-sjuggerud p-teeka-tiwari
  p-thomas-gentile p-timothy-sykes p-todd-gordon p-toni-turner person pesavento pnavarro ponsi poulos ppontikis primo pring pruitt
  pshah quant radge ralevy raschke rmohindar roberts rrotella rteo ruggiero sands satchell scart schlossberg schutzman schwager
  sduddella seasonal siligardos sperandeo stovall stridsman swingstk tharp thayes thomsett timers vanvliet vince weinstein
  weissman wilcox wilder wthorp wyckoff
`.trim().split(/\s+/));
/** A second card for the same person uses the first card's photo. */
const SAME: Record<string, string> = {
  "jbscft": "bernstein",
  "p-ashwani-gujral": "gujral",
  "p-benjamin-vliet": "vanvliet",
  "p-boris-schlossberg": "schlossberg",
  "p-buff-dormeier": "bdormeier",
  "p-charles-lebeau": "lebeau",
  "p-cole-wilcox": "wilcox",
  "p-darrell-jobman": "jobman",
  "p-david-bowden": "dbowden",
  "p-david-linton": "linton",
  "p-douglas-roberts": "roberts",
  "p-edward-ponsi": "ponsi",
  "p-frank-fabozzi": "fabozzi",
  "p-gary-antonacci": "momentum",
  "p-geoff-bysshe": "quant",
  "p-george-fontanills": "fontanills",
  "p-george-pruitt": "pruitt",
  "p-gregory-gregoriou": "gregoriou",
  "p-jack-schwager": "schwager",
  "p-james-dicks": "jdicks",
  "p-jay-kaeppel": "seasonal",
  "p-jeffrey-augen": "augen",
  "p-jeffrey-kennedy": "kennedy",
  "p-john-carter": "jcarter",
  "p-john-forman": "forman",
  "p-john-murphy": "murphy",
  "p-john-person": "person",
  "p-joseph-corona": "jcorona",
  "p-joseph-duarte": "jduarte",
  "p-joseph-duffy": "duffy",
  "p-kathy-lien": "lien",
  "p-laurence-pesavento": "pesavento",
  "p-mark-fisher": "fishermark",
  "p-mark-mcrae": "mmcrae",
  "p-mark-shipman": "mshipman",
  "p-martin-pring": "pring",
  "p-martin-zweig": "timers",
  "p-michael-bryant": "mbryant",
  "p-michael-covel": "covel",
  "p-michael-thomsett": "thomsett",
  "p-murray-gunn": "gunn",
  "p-prashant-shah": "pshah",
  "p-ralph-vince": "vince",
  "p-richard-arms": "arms",
  "p-richard-wyckoff": "wyckoff",
  "p-robert-rotella": "rrotella",
  "p-russell-sands": "sands",
  "p-scott-carney": "carney",
  "p-steven-bigalow": "bigalow",
  "p-steven-nison": "nison",
  "p-steven-palmquist": "swingstk",
  "p-steven-satchell": "satchell",
  "p-thomas-busby": "busby",
  "p-thomas-hartle": "hartle",
  "p-urban-jaekle": "jaekle",
  "p-victor-sperandeo": "sperandeo",
  "p-william-poulos": "poulos",
};
export function portraitOf(id: string) {
  const file = Object.hasOwn(SAME, id) ? SAME[id] : id;
  return FILES.has(file) ? `img/gurus/${file}.jpg` : "";
}
export const portraitFiles = () => [...FILES];
export const sharedPortraits = () => Object.entries(SAME);
