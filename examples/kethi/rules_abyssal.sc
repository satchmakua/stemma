// The Kethi who went DOWN: a blue shift, then the dimming of the last flash.
//
// Run over fixtures/luminous_kethi.ron. Water absorbs red light within the first ten
// metres or so and lets blue carry furthest; that is physics, and it is why real
// deep-sea bioluminescence is mostly blue. So the steady deep-red glow cools until it
// is the cold glow, and the two signals merge (r_a01).
//
// Below the shelf the predators hunt by light. A bright quick flicker at the END of a
// word is the part that lingers, and a speaker who ends on one is found; r_a02 dims it
// to the dim flicker the language already had. Both are mergers: the engine cannot mint
// a signal, because nobody has reviewed a canon of light, so it does not pretend to.
rules rules_abyssal "The ones who went down":
  note: "A blue shift, then word-final dimming under predation."

rule r_a01 "Blue shift":
  note: "The steady deep glow loses its long wavelength and merges with the cold glow."
  at: 200
  target: [+luminous, +long_wave, +saturated, +bright, -pulsed]
  change: set [-long_wave]

rule r_a02 "Final dimming":
  note: "A bright quick flicker at the end of a word dims and cools."
  at: 650
  target: [+luminous, +pulsed, +rapid, +bright]
  environment: _ #
  change: set [-bright, -long_wave]
