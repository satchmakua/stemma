// Toward the dark: i-UMLAUT, and then the death of the vowel that caused it.
//
// The people who walked shadow-ward went to live under the stars, and their vowels
// moved forward in the mouth.
//
// r_n01 is i-umlaut, the change that gave English foot/feet and mouse/mice: a back
// vowel fronts when the next syllable holds an /i/, so u o a become y ø æ. At that
// point the new vowels are predictable, mere shadows of the /i/ that follows them.
//
// r_n02 then deletes final unstressed vowels, and with them many of those /i/s. The
// cause is gone and the effect remains: the fronted vowels can no longer be predicted
// from anything, so they have become phonemes of their own. Linguists call that
// phonologization, and the trace of a word shows it happening, step by step.
rules rules_nightward "Toward the dark":
  note: "i-umlaut, then the loss of the vowel that caused it."

rule r_n01 "i-umlaut":
  note: "A back vowel fronts when the next syllable has /i/: u o a > y ø æ."
  at: 250
  target: [+syllabic, +back]
  environment: _ [+consonantal] [+syllabic, +high, -back]
  change: set [-back]

rule r_n02 "Final vowel loss":
  note: "A word-final unstressed vowel is lost, and with it many of the /i/s that caused the umlaut."
  at: 600
  target: [+syllabic, unstressed]
  environment: _ #
  change: delete

rule r_n03 "Nasal place assimilation":
  note: "A nasal takes the place of articulation of a following stop."
  at: 900
  target: [+nasal]
  environment: _ [-sonorant, -continuant]
  change: copy place from after[0]
