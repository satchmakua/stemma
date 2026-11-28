// The ones who stayed in the ring: PALATALIZATION, and then the glides are lost.
//
// The ring-keepers never left the dusk, and their consonants moved up toward the
// palate whenever a front vowel followed, the way Latin c softened before e and i on
// its way to Italian.
//
// r_r01 makes n and l palatal before /i/, giving ɲ and ʎ; r_r02 softens k to the
// fricative ç before any front vowel, the sound of German "ich". Neither sound exists
// in Proto-Vael, and the engine mints both from its reference table.
//
// r_r03 then deletes the glides w and j everywhere. Watch what that does to the
// ring-keepers' alphabet: the letters for w and j are still there, and now write
// nothing at all.
rules rules_ringward "The ones who stayed":
  note: "Palatalization before front vowels, then the glides are lost."

rule r_r01 "Palatalization of n and l":
  note: "n and l become palatal before /i/: n l > ɲ ʎ."
  at: 350
  target: [+sonorant, +coronal, -trill]
  environment: _ [+syllabic, +high, -back]
  change: set [-coronal, +dorsal, +high, -low, -back, -round]

rule r_r02 "Velar softening":
  note: "k becomes the palatal fricative ç before a front vowel."
  at: 500
  target: [-sonorant, -continuant, -voice, +dorsal]
  environment: _ [+syllabic, -back]
  change: set [+continuant, -back]

rule r_r03 "Glide loss":
  note: "w and j are lost everywhere."
  at: 750
  target: [-consonantal, -syllabic]
  change: delete
