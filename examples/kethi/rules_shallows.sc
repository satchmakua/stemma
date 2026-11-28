// The Kethi who went UP, toward the warm layer where a little sunlight still reaches.
//
// Run over fixtures/luminous_kethi.ron. Against even faint daylight a pale, dim glow
// cannot be seen at all, so the pale glow drops out of every word (r_s01). A steady
// glow is hard to pick out of a lit background, and a pulsing one is not, so the deep
// glow begins to pulse slowly and merges with the slow flicker (r_s02).
//
// The ORDER matters. r_s02 runs over words r_s01 has already shortened, so a word that
// was pale-deep-pale is a single slow flicker by the end: three signals into one.
rules rules_shallows "The ones who went up":
  note: "Pale glows are lost in daylight; the deep glow starts to pulse."

rule r_s01 "Pale loss":
  note: "The pale glow cannot be seen against daylight and is lost."
  at: 300
  target: [+luminous, -bright, -pulsed]
  change: delete

rule r_s02 "Pulsing":
  note: "The steady deep glow pulses slowly to stand out, merging with the slow flicker."
  at: 600
  target: [+luminous, +bright, +long_wave, +saturated, -pulsed]
  change: set [+pulsed, -rapid]
