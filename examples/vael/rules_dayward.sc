// Toward the burning side: a lenition CHAIN SHIFT, then final vowel loss.
//
// The people who walked sunward kept walking until the light was too much, and their
// language softened on the way. The interesting part is the ORDER (§11.3).
//
// r_d01 turns the voiced stops b d g into fricatives β z ɣ between vowels. Only then
// does r_d02 voice the voiceless stops p t k into b d g. Because spirantization has
// already run, those NEW voiced stops are never touched by it: the old three-way
// contrast survives, every member shifted one notch softer. Spanish did exactly this
// (Latin lupu > lobo, while an old b became [β]).
//
// Swap the two rules and it collapses instead: p would become b, and then β, and fall
// in with the old b. The trace of any word shows which order it lived through.
rules rules_dayward "Toward the burning side":
  note: "A lenition chain shift, then the loss of final vowels."

rule r_d01 "Spirantization of voiced stops":
  note: "A voiced stop becomes a fricative between vowels: b d g > β z ɣ."
  at: 300
  target: [-sonorant, -continuant, +voice]
  environment: [+syllabic] _ [+syllabic]
  change: set [+continuant]

rule r_d02 "Intervocalic voicing":
  note: "A voiceless stop voices between vowels: p t k > b d g, which r_d01 has already finished with."
  at: 550
  target: [-sonorant, -continuant, -voice]
  environment: [+syllabic] _ [+syllabic]
  change: set [+voice]

rule r_d03 "Final vowel loss":
  note: "A word-final unstressed vowel is lost."
  at: 800
  target: [+syllabic, unstressed]
  environment: _ #
  change: delete
