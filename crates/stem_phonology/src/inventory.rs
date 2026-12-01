//! The phoneme inventory and its validation.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use stem_core::{Issue, PhonemeId, Severity, Validate, ValidationReport};

use crate::features::Feature;
use crate::phoneme::{Phoneme, SegmentKind};

/// Questions that always have an answer for a **spoken** segment. A segment that ducks
/// one cannot be matched reliably by any M3 rule, so leaving one out is an error
/// rather than a stylistic choice.
///
/// Renamed from `REQUIRED_OF_ALL` at M24 with no change of contents: the doc comment
/// already said *spoken*, and until M24 there was nothing else for a unit to be. It is
/// now one of two top-level sets, chosen by the same conditional geometry that already
/// picks `REQUIRED_OF_DORSAL`.
const REQUIRED_OF_SPOKEN: &[Feature] = &[
    Feature::Syllabic,
    Feature::Consonantal,
    Feature::Sonorant,
    Feature::Approximant,
    Feature::Continuant,
    Feature::Nasal,
    Feature::Lateral,
    Feature::Trill,
    Feature::Voice,
    Feature::Labial,
    Feature::Coronal,
    Feature::Dorsal,
];

/// Height, backness and rounding are contrastive for anything articulated with the
/// tongue body — every vowel, every velar, and both glides. Requiring them of all
/// and only `[+dorsal]` segments is what makes `[+dorsal]` a usable class.
const REQUIRED_OF_DORSAL: &[Feature] =
    &[Feature::High, Feature::Low, Feature::Back, Feature::Round];

/// Rounding is a labial gesture, so a labial segment always answers it.
const REQUIRED_OF_LABIAL: &[Feature] = &[Feature::Round];

/// Questions that always have an answer for a **light signal** (M24) — the luminous
/// channel's counterpart of [`REQUIRED_OF_SPOKEN`].
///
/// A signal that did not say whether it was bright could not be matched by any rule
/// about brightness, which is the identical failure the spoken set exists to prevent.
/// `rapid` is not here: a steady glow has no pulse rate, so it is required only of
/// `[+pulsed]` — the `round`-on-labials pattern exactly.
const REQUIRED_OF_LUMINOUS: &[Feature] = &[
    Feature::Bright,
    Feature::LongWave,
    Feature::Saturated,
    Feature::Pulsed,
];

/// Pulse rate is contrastive only where there are pulses.
const REQUIRED_OF_PULSED: &[Feature] = &[Feature::Rapid];

/// Which required features this bundle fails to value, in frozen [`Feature::ALL`]
/// order.
///
/// **The single implementation of the `REQUIRED_OF_SPOKEN` / `REQUIRED_OF_LUMINOUS` /
/// `REQUIRED_OF_LABIAL` geometry**, extracted from `check_features` at M3 so it
/// has exactly three callers:
///
/// 1. [`PhonemeInventory`]'s `validate` → `missing_required_feature` (Error);
/// 2. the reference table's construction test — every row is a legal phoneme;
/// 3. the rule engine — a site whose output bundle fails this is not applied.
///
/// If the engine could write a bundle the validator calls broken, the two would
/// disagree. They cannot, because they are the same function. This is the
/// concrete discharge of the defect class this project has already been bitten
/// by.
pub fn required_features_missing(bundle: crate::FeatureBundle) -> Vec<Feature> {
    use crate::Sign;
    // M24: WHICH CHANNEL is this unit on? `[+luminous]` is the luminous channel's
    // major-class dimension, exactly as `[+consonantal]` is speech's, and asking the
    // bundle rather than the phoneme is deliberate — the rule engine calls this on an
    // *output* bundle that has no phoneme attached yet, and that is the call that keeps
    // the validator and the engine from disagreeing.
    //
    // A vocal segment values none of the luminous dimensions, so it takes the spoken
    // branch and behaves exactly as it did before M24. That is the acceptance clause
    // "every existing vocal fixture produces byte-identical output afterwards", here.
    let luminous = bundle.is(Feature::Luminous, Sign::Plus);
    let dorsal = bundle.is(Feature::Dorsal, Sign::Plus);
    let labial = bundle.is(Feature::Labial, Sign::Plus);
    let pulsed = bundle.is(Feature::Pulsed, Sign::Plus);
    Feature::ALL
        .iter()
        .copied()
        .filter(|f| {
            let required = if luminous {
                REQUIRED_OF_LUMINOUS.contains(f) || (pulsed && REQUIRED_OF_PULSED.contains(f))
            } else {
                REQUIRED_OF_SPOKEN.contains(f)
                    || (dorsal && REQUIRED_OF_DORSAL.contains(f))
                    || (labial && REQUIRED_OF_LABIAL.contains(f))
            };
            required && !bundle.is_specified(*f)
        })
        .collect()
}

/// Why a feature was required *of this bundle*, for the diagnostic message.
///
/// Takes the bundle because `round` sits in both conditional tables: on a
/// `[+labial -dorsal]` segment it is the labial rule that demands it, and naming
/// the dorsal rule there would send the author looking at the wrong articulator.
fn requirement_reason(feature: Feature, bundle: crate::FeatureBundle) -> &'static str {
    use crate::Sign;
    if bundle.is(Feature::Luminous, Sign::Plus) {
        // M24's channel branch. The order matters for the same reason `round` does:
        // naming the wrong rule sends an author looking at the wrong dimension.
        return if REQUIRED_OF_PULSED.contains(&feature) {
            "required of every [+pulsed] signal"
        } else {
            "required of every [+luminous] signal"
        };
    }
    if REQUIRED_OF_SPOKEN.contains(&feature) {
        "required of every spoken segment"
    } else if bundle.is(Feature::Dorsal, Sign::Plus) && REQUIRED_OF_DORSAL.contains(&feature) {
        "required of every [+dorsal] segment"
    } else {
        "required of every [+labial] segment"
    }
}

// --- Shared typological thresholds (M7, §17). ---
//
// One source of truth: both the plausibility *warnings* (below) and the
// *rarity band* ([`PhonemeInventory::rarity`]) read these, so the descriptive
// band can never disagree with the check that fired — the boundary that keeps
// the M7 profile a projection of the report, not a second opinion
// (`docs/adr/0009`). Integer, so no float reaches validation output (§9.4).

/// Above this consonant-to-vowel ratio (integer, `consonants > RATIO * vowels`)
/// the inventory is typologically lopsided. Natural languages cluster around 4:1;
/// Ubykh, an extreme real case, reaches roughly 40:1. Set well past attested
/// territory so it warns about the genuinely unusual, not the merely
/// consonant-heavy.
pub const LOPSIDED_RATIO: usize = 20;

/// Attested consonant inventories cluster ~19–25 (WALS 1A "average"; mean ~22);
/// only the Khoisan and NW-Caucasian extremes pass ~45, reaching the 80s (!Xóõ).
pub const LARGE_CONSONANT_COUNT: usize = 45;

/// Plain-quality vowel systems top out in the teens; past 15 is typologically
/// striking. (No *small*-vowel floor: a two-vowel system is attested — §17 says
/// report, do not police.)
pub const LARGE_VOWEL_COUNT: usize = 15;

/// Smaller than any attested language — Rotokas, near the floor, has ~11.
pub const VERY_SMALL_TOTAL: usize = 5;

/// A qualitative typological-rarity band for an inventory (`DESIGN.md` §17, M7).
///
/// Enum, not a percentage: §9.4 forbids a float reaching output, and a band the
/// user can reason about beats an opaque number that fakes precision (§17:
/// transparent, not authoritarian). `Rare` fires **exactly when** one of the
/// inventory size warnings/notes fires — the band summarises the same checks over
/// the same shared constants, never a second opinion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rarity {
    /// Within the ordinary attested range.
    Typical,
    /// Striking but within speculative reach; no warning fires here.
    Unusual,
    /// Past all attested territory; a size warning/note fires too.
    Rare,
}

/// The set of contrastive sounds available to one language.
///
/// Order is preserved. Inventories are authored by hand in fixtures and read in
/// exports, and phonologists group segments meaningfully (stops, then fricatives,
/// then nasals…) — reordering them would destroy information the author put there.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PhonemeInventory {
    phonemes: Vec<Phoneme>,
}

impl PhonemeInventory {
    /// An empty inventory.
    pub fn new() -> Self {
        Self::default()
    }

    /// Builds an inventory from a sequence of phonemes.
    ///
    /// No validation happens here — construction always succeeds, and
    /// [`Validate::validate`] reports what is wrong. Keeping the two apart lets
    /// the CLI load a broken fixture and *explain* it rather than just refusing.
    pub fn from_phonemes(phonemes: impl IntoIterator<Item = Phoneme>) -> Self {
        Self {
            phonemes: phonemes.into_iter().collect(),
        }
    }

    /// Appends a phoneme.
    pub fn push(&mut self, phoneme: Phoneme) -> &mut Self {
        self.phonemes.push(phoneme);
        self
    }

    /// Looks a phoneme up by ID.
    pub fn get(&self, id: &PhonemeId) -> Option<&Phoneme> {
        self.phonemes.iter().find(|p| &p.id == id)
    }

    /// Looks a phoneme up by ID, erroring if absent.
    ///
    /// # Errors
    ///
    /// Returns [`stem_core::StemmaError::NotFound`] if no phoneme has that id.
    pub fn require(&self, id: &PhonemeId) -> stem_core::Result<&Phoneme> {
        self.get(id)
            .ok_or_else(|| stem_core::StemmaError::not_found("phoneme", id))
    }

    /// Every phoneme, in authored order.
    pub fn iter(&self) -> impl Iterator<Item = &Phoneme> {
        self.phonemes.iter()
    }

    /// Every phoneme of a given kind, in authored order.
    pub fn of_kind(&self, kind: SegmentKind) -> impl Iterator<Item = &Phoneme> {
        self.phonemes.iter().filter(move |p| p.kind == kind)
    }

    /// The consonants.
    pub fn consonants(&self) -> impl Iterator<Item = &Phoneme> {
        self.of_kind(SegmentKind::Consonant)
    }

    /// The channel signals — units of a non-vocal system (M24).
    ///
    /// Separate from [`Self::consonants`] and [`Self::vowels`] rather than folded into
    /// either, because every check that reads those two is asking a question about a
    /// syllable and a signal has none. A vocal inventory returns nothing here and is
    /// completely unaffected.
    pub fn signals(&self) -> impl Iterator<Item = &Phoneme> {
        self.iter().filter(|p| p.kind == SegmentKind::Signal)
    }

    /// The vowels.
    pub fn vowels(&self) -> impl Iterator<Item = &Phoneme> {
        self.of_kind(SegmentKind::Vowel)
    }

    /// The generation candidates of one slot class: ids and weights, in **authored
    /// order**, as parallel `Vec`s.
    ///
    /// Authored order is part of the determinism contract (`DESIGN.md` §9.4) — the
    /// weights reach a prefix-sum array, so reordering them rewrites every
    /// generated language. Returning `Vec`s rather than an iterator over a map is
    /// the point, not an implementation detail.
    pub fn candidates(&self, kind: SegmentKind) -> (Vec<PhonemeId>, Vec<u32>) {
        self.of_kind(kind)
            .map(|p| (p.id.clone(), p.frequency_weight))
            .unzip()
    }

    /// The first phoneme whose bundle is byte-identical to `bundle`, in authored
    /// order.
    ///
    /// "First in authored order" is a pin, not an accident: `identical_features`
    /// is deliberately only a Warning (length, tone and phonation are not
    /// modelled, so /a/ and /aː/ legitimately collide), so a valid language may
    /// contain two phonemes with one bundle. When it does, resolution reports
    /// `ambiguous_target_symbol` rather than choosing silently — see
    /// [`Self::all_by_bundle`].
    pub fn by_bundle(&self, bundle: crate::FeatureBundle) -> Option<&Phoneme> {
        self.phonemes.iter().find(|p| p.features == bundle)
    }

    /// Every phoneme with this exact bundle, in authored order.
    pub fn all_by_bundle(&self, bundle: crate::FeatureBundle) -> Vec<&Phoneme> {
        self.phonemes
            .iter()
            .filter(|p| p.features == bundle)
            .collect()
    }

    /// The phoneme holding this IPA string, if any.
    ///
    /// Used before minting, so the engine can never manufacture `duplicate_ipa` —
    /// an Error — by giving a new phoneme a glyph the language already writes.
    ///
    /// Comparison is **byte-exact**, not canonical-equivalence: an author glyph
    /// saved decomposed (NFD `c` + U+0327) will not match the reference table's
    /// precomposed `ç`, so in that corner a mint can slip past the guard and
    /// leave two indistinguishably rendered glyphs in one inventory. Closing it
    /// wants Unicode normalization data — an `ipa_not_nfc` warning that normalizes
    /// once at the file boundary. **M7 deliberately does not ship it:** M7 is
    /// §17's *typological* plausibility profile, and this is a *data-hygiene /
    /// interchange* check that would pull in a Unicode-normalization dependency
    /// for one warning (DESIGN.md: don't reach for a heavyweight dependency for a
    /// small need). It belongs to a later data-hygiene pass, not the profile.
    pub fn by_ipa(&self, ipa: &str) -> Option<&Phoneme> {
        self.phonemes.iter().find(|p| p.ipa == ipa)
    }

    /// The phoneme whose **written** form (romanisation, else IPA) is exactly
    /// `written`, in authored order.
    ///
    /// The inverse of [`Phoneme::written`], and the lookup [`Root::parse`] needs to
    /// turn a form somebody typed back into segments (M16). Authored order decides
    /// when two phonemes render alike — which `duplicate_ipa` reports and
    /// `homophones` expects, so this returns the *first*, deterministically, rather
    /// than pretending the question has one answer.
    ///
    /// [`Root::parse`]: crate::Root::parse
    pub fn by_written(&self, written: &str) -> Option<&Phoneme> {
        self.phonemes.iter().find(|p| p.written() == written)
    }

    /// How many phonemes the inventory holds.
    pub fn len(&self) -> usize {
        self.phonemes.len()
    }

    /// Whether the inventory holds no phonemes.
    pub fn is_empty(&self) -> bool {
        self.phonemes.is_empty()
    }

    /// The typological-rarity band (§17, M7), over the same shared constants the
    /// size warnings use — so `Rare` holds **exactly when** a size warning/note
    /// fires. Integer arithmetic (ratio by cross-multiplication).
    ///
    /// A *vowelless* inventory (`v == 0`, `c > 0`) is **not** `Rare`: it trips
    /// only the `no_nucleus` Error, which is not a size code, so scoring it `Rare`
    /// would break the projection invariant. An *empty* inventory is handled
    /// first — see below.
    pub fn rarity(&self) -> Rarity {
        let c = self.consonants().count();
        let v = self.vowels().count();
        let total = c + v;

        // An empty inventory is the structural `empty` Error's domain: `validate`
        // early-returns on it *before* the plausibility section, so NONE of the
        // size checks fire. The band must mirror that — otherwise `Rare` (which
        // `c == 0`/`total < 5` would otherwise assert) has no size warning behind
        // it, breaking the projection invariant. No phonemes, no rarity concern.
        if total == 0 {
            return Rarity::Typical;
        }

        // Rare — past all attested territory. Each disjunct has a warning/note
        // partner that fires here (a vowelless `c == 0` never reaches this branch
        // because it needs vowels to be non-empty; the all-vowel `c == 0` case is
        // partnered by `no_consonants`). So the band and the checks cannot disagree.
        if c == 0
            || c > LARGE_CONSONANT_COUNT
            || v > LARGE_VOWEL_COUNT
            || (v > 0 && c > LOPSIDED_RATIO * v)
            || total < VERY_SMALL_TOTAL
        {
            return Rarity::Rare;
        }
        // Unusual — a softer descriptive middle (WALS "large" territory, ~26–33
        // consonants), with no warning partner: a language may be striking without
        // deserving a warning. Presentational only.
        if c > 33 || v > 9 || (v > 0 && c > 8 * v) || total < 8 {
            return Rarity::Unusual;
        }
        Rarity::Typical
    }
}

impl<'a> IntoIterator for &'a PhonemeInventory {
    type Item = &'a Phoneme;
    type IntoIter = std::slice::Iter<'a, Phoneme>;

    fn into_iter(self) -> Self::IntoIter {
        self.phonemes.iter()
    }
}

impl FromIterator<Phoneme> for PhonemeInventory {
    fn from_iter<T: IntoIterator<Item = Phoneme>>(iter: T) -> Self {
        Self::from_phonemes(iter)
    }
}

impl Validate for PhonemeInventory {
    fn validate(&self) -> ValidationReport {
        let mut report = ValidationReport::new();

        if self.phonemes.is_empty() {
            report.error("empty", "the inventory has no phonemes");
            return report;
        }

        // --- Structural integrity: these break the engine. ---
        let mut seen_ids: HashMap<&str, usize> = HashMap::new();
        let mut seen_ipa: HashMap<&str, usize> = HashMap::new();

        for phoneme in &self.phonemes {
            if phoneme.id.is_empty() {
                report.push(
                    Issue::new(Severity::Error, "empty_id", "a phoneme has an empty id")
                        .about(&phoneme.ipa),
                );
            }
            if phoneme.ipa.trim().is_empty() {
                report.push(
                    Issue::new(
                        Severity::Error,
                        "empty_ipa",
                        "a phoneme has an empty IPA form",
                    )
                    .about(&phoneme.id),
                );
            }
            if phoneme.frequency_weight == 0 {
                report.push(
                    Issue::new(
                        Severity::Error,
                        "bad_weight",
                        "a weight of 0 makes this phoneme unselectable; remove it from the \
                         inventory instead if that is what you mean",
                    )
                    .about(&phoneme.id),
                );
            }

            self.check_features(phoneme, &mut report);

            *seen_ids.entry(phoneme.id.as_str()).or_default() += 1;
            *seen_ipa.entry(phoneme.ipa.as_str()).or_default() += 1;
        }

        for (id, count) in sorted_duplicates(&seen_ids) {
            report.push(
                Issue::new(
                    Severity::Error,
                    "duplicate_id",
                    format!("{count} phonemes share this id; ids must be unique"),
                )
                .about(id),
            );
        }

        // Two phonemes with the same IPA are not contrastive — by definition they
        // are one phoneme. This is a modelling error, not a stylistic one.
        for (ipa, count) in sorted_duplicates(&seen_ipa) {
            report.push(
                Issue::new(
                    Severity::Error,
                    "duplicate_ipa",
                    format!(
                        "{count} phonemes share the IPA form /{ipa}/; they are not contrastive"
                    ),
                )
                .about(ipa),
            );
        }

        // --- Scientific sanity: DESIGN.md §16.5. ---
        let vowels = self.vowels().count();
        let consonants = self.consonants().count();

        // M24: the nucleus question is a question about SYLLABLES, and an inventory
        // made entirely of channel signals has none. Decided intrinsically — this
        // function takes no context and `stem_phonology` cannot see an embodiment
        // profile — and the test is exact: *every* unit is a signal.
        //
        // A MIXED inventory still answers the vocal question, because a language with
        // even one vowel is making a claim about syllables. An empty one is caught by
        // `empty` above. So no vocal inventory anywhere is affected.
        let all_signals = self.signals().count() == self.phonemes.len();

        if vowels == 0 && !all_signals {
            report.error(
                "no_nucleus",
                "no phoneme can be a syllable nucleus, so no syllable can be formed                  (a non-vocal language will need the alien modality model of §7.7)",
            );
        }

        // --- Plausibility: unusual, but the user may mean it (§17). Every check
        // here is a Warning or Note — a weird-but-well-formed language stays
        // valid (`is_ok()`), because §17 reports, it does not police. Each rarity
        // trigger reads a shared threshold constant so the rarity *band* agrees. ---
        // Likewise: "all vowels" is only remarkable if there are vowels. An inventory
        // of channel signals is not a vowel system with the consonants missing.
        if consonants == 0 && !all_signals {
            report.warn(
                "no_consonants",
                "the inventory is all vowels; this is typologically unattested",
            );
        } else if vowels > 0 && consonants > LOPSIDED_RATIO * vowels {
            // Integer cross-multiplication — no float on the validation path.
            report.warn(
                "lopsided_inventory",
                format!(
                    "{consonants} consonants to {vowels} vowels is far outside the attested \
                     range (natural languages cluster near 4:1); possible as a speculative \
                     design, but it deserves a historical explanation"
                ),
            );
        }

        // The §17 "80 consonants" case — a size warning the ratio check alone
        // misses (an 80C/40V inventory is ratio 2:1 yet wildly unusual by count).
        if consonants > LARGE_CONSONANT_COUNT {
            report.warn(
                "large_consonant_inventory",
                format!(
                    "this inventory has {consonants} consonants; only a handful of attested \
                     languages exceed ~{LARGE_CONSONANT_COUNT} (the Khoisan and NW-Caucasian \
                     extremes reach the 80s), so it is possible as a speculative design but \
                     deserves a historical explanation"
                ),
            );
        }
        if vowels > LARGE_VOWEL_COUNT {
            report.warn(
                "large_vowel_inventory",
                format!(
                    "this inventory has {vowels} vowels; the largest attested plain-quality \
                     systems sit in the teens, so a system this large is possible but \
                     typologically striking — worth a note in the language's history"
                ),
            );
        }

        if self.phonemes.len() < VERY_SMALL_TOTAL {
            report.note(
                "very_small_inventory",
                format!(
                    "{} phonemes is smaller than any attested language (Rotokas, near the floor, \
                     has around 11)",
                    self.phonemes.len()
                ),
            );
        }

        self.check_identical_bundles(&mut report);
        self.check_weight_sums(&mut report);

        report
    }
}

impl PhonemeInventory {
    /// Feature checks for one phoneme.
    ///
    /// A wholly featureless phoneme reports **once**, not twelve times: an M0-era
    /// file has no features anywhere, and burying the author in a wall of
    /// `missing_required_feature` would obscure the single thing they need to know.
    fn check_features(&self, phoneme: &Phoneme, report: &mut ValidationReport) {
        if phoneme.features.is_empty() {
            // Error since M3, keeping the promise recorded here and in
            // at M1: "this becomes an Error in M3, when a rule
            // engine exists that can do nothing with such a segment." That engine
            // now exists and gates on this. Pre-M1 files still *load* —
            // `DESIGN.md`'s constraint is about loading — and still generate,
            // because `generation_blocking` filters this code for the paths that
            // never read features.
            report.push(
                Issue::new(
                    Severity::Error,
                    "features_unspecified",
                    "this phoneme has no phonological features, so no sound-change rule \
                     can ever match it (`DESIGN.md` §7.1)",
                )
                .about(&phoneme.id),
            );
            return;
        }

        for feature in required_features_missing(phoneme.features) {
            report.push(
                Issue::new(
                    Severity::Error,
                    "missing_required_feature",
                    format!(
                        "`{}` is unvalued, but it is {}; leaving it out would make \
                         \"not specified\" indistinguishable from \"the author forgot\"",
                        feature.name(),
                        requirement_reason(feature, phoneme.features)
                    ),
                )
                .about(&phoneme.id),
            );
        }

        // Rounding IS a labial gesture — that is the stated reason rounded vowels
        // are `[+labial]` and the reason `[+labial]` and `[+dorsal]` both require a
        // `round` value. A segment claiming `[+round -labial]` therefore contradicts
        // the model: a labialised velar /kʷ/ authored that way would validate clean
        // and then escape every `[+labial]` rule in M3, silently.
        if phoneme.features.is(Feature::Round, crate::Sign::Plus)
            && phoneme.features.is(Feature::Labial, crate::Sign::Minus)
        {
            report.push(
                Issue::new(
                    Severity::Warning,
                    "round_without_labial",
                    "this phoneme is [+round] but [-labial]; rounding is a labial gesture, so \
                     it would escape every [+labial] rule (a labialised /kʷ/ is \
                     [+labial +dorsal +round])",
                )
                .about(&phoneme.id),
            );
        }

        // Deliberately asymmetric. The reverse — `kind: consonant` with
        // `[+syllabic]` — is a real and common thing (syllabic nasals and liquids)
        // and is not flagged.
        if phoneme.kind.is_nucleus() && phoneme.features.is(Feature::Syllabic, crate::Sign::Minus) {
            report.push(
                Issue::new(
                    Severity::Warning,
                    "nucleus_not_syllabic",
                    "this phoneme fills vowel slots but is [-syllabic]; one of the two is \
                     probably wrong",
                )
                .about(&phoneme.id),
            );
        }
    }

    /// Two segments with byte-identical non-empty bundles cannot be told apart by
    /// any rule M3 will write.
    ///
    /// Warning rather than Error because length, tone and phonation are not
    /// modelled yet, so /a/ and /aː/ would legitimately collide today. It wants to
    /// become an Error once they exist.
    fn check_identical_bundles(&self, report: &mut ValidationReport) {
        // Collect and sort rather than iterating a grouping map — report order must
        // not vary between runs. Same discipline as `sorted_duplicates`.
        //
        // Each pair is normalised *within itself* before the collection is sorted.
        // Sorting only the outer list is not enough: the same two phonemes in the
        // opposite authored order would yield `(b, a)` instead of `(a, b)`, so the
        // report would still depend on inventory order. A collision is symmetric,
        // so its rendering must be too.
        let mut collisions: Vec<(&str, &str)> = Vec::new();
        for (i, a) in self.phonemes.iter().enumerate() {
            if a.features.is_empty() {
                continue;
            }
            for b in &self.phonemes[i + 1..] {
                if a.features == b.features {
                    let (first, second) = if a.id <= b.id {
                        (a.id.as_str(), b.id.as_str())
                    } else {
                        (b.id.as_str(), a.id.as_str())
                    };
                    collisions.push((first, second));
                }
            }
        }
        collisions.sort_unstable();

        for (a, b) in collisions {
            report.push(
                Issue::new(
                    Severity::Warning,
                    "identical_features",
                    format!(
                        "`{a}` and `{b}` have identical feature bundles, so no sound-change \
                         rule can distinguish them"
                    ),
                )
                .about(format!("{a}, {b}")),
            );
        }
    }

    /// The weights of one slot class must fit in a `u32`.
    ///
    /// Caught here so `stemma validate` cannot say a language is fine while
    /// `generate-roots` fails on it — a validator that disagrees with the engine is
    /// worse than no validator.
    fn check_weight_sums(&self, report: &mut ValidationReport) {
        for (kind, label) in [
            (SegmentKind::Consonant, "consonant"),
            (SegmentKind::Vowel, "vowel"),
        ] {
            let total = self
                .of_kind(kind)
                .try_fold(0u32, |acc, p| acc.checked_add(p.frequency_weight));
            if total.is_none() {
                report.error(
                    "weight_sum_overflow",
                    format!(
                        "the {label} frequency weights sum past u32::MAX, which the weighted \
                         sampler cannot represent; scale them down"
                    ),
                );
            }
        }
    }
}

/// Duplicate keys with their counts, sorted for deterministic report ordering.
///
/// `HashMap` iteration order varies between runs; validation output is snapshot-
/// tested and read by humans, so it must not.
fn sorted_duplicates<'a>(counts: &HashMap<&'a str, usize>) -> Vec<(&'a str, usize)> {
    let mut duplicates: Vec<_> = counts
        .iter()
        .filter(|&(_, &count)| count > 1)
        .map(|(&key, &count)| (key, count))
        .collect();
    duplicates.sort_unstable();
    duplicates
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fully featured since M3: `features_unspecified` is an Error now, and this
    /// helper serves tests whose point is that a *sound* inventory is clean.
    /// Bundles are the reference fixture's own values.
    fn tiny_inventory() -> PhonemeInventory {
        PhonemeInventory::from_phonemes([
            featured(
                "ph_p",
                "p",
                SegmentKind::Consonant,
                &[
                    "-syllabic",
                    "+consonantal",
                    "-sonorant",
                    "-approximant",
                    "-continuant",
                    "-nasal",
                    "-lateral",
                    "-trill",
                    "-voice",
                    "+labial",
                    "-coronal",
                    "-dorsal",
                    "-round",
                ],
            ),
            featured(
                "ph_t",
                "t",
                SegmentKind::Consonant,
                &[
                    "-syllabic",
                    "+consonantal",
                    "-sonorant",
                    "-approximant",
                    "-continuant",
                    "-nasal",
                    "-lateral",
                    "-trill",
                    "-voice",
                    "-labial",
                    "+coronal",
                    "-dorsal",
                ],
            ),
            featured(
                "ph_k",
                "k",
                SegmentKind::Consonant,
                &[
                    "-syllabic",
                    "+consonantal",
                    "-sonorant",
                    "-approximant",
                    "-continuant",
                    "-nasal",
                    "-lateral",
                    "-trill",
                    "-voice",
                    "-labial",
                    "-coronal",
                    "+dorsal",
                    "+high",
                    "-low",
                    "+back",
                    "-round",
                ],
            ),
            featured(
                "ph_a",
                "a",
                SegmentKind::Vowel,
                &[
                    "+syllabic",
                    "-consonantal",
                    "+sonorant",
                    "+approximant",
                    "+continuant",
                    "-nasal",
                    "-lateral",
                    "-trill",
                    "+voice",
                    "-labial",
                    "-coronal",
                    "+dorsal",
                    "-high",
                    "+low",
                    "+back",
                    "-round",
                ],
            ),
            featured(
                "ph_i",
                "i",
                SegmentKind::Vowel,
                &[
                    "+syllabic",
                    "-consonantal",
                    "+sonorant",
                    "+approximant",
                    "+continuant",
                    "-nasal",
                    "-lateral",
                    "-trill",
                    "+voice",
                    "-labial",
                    "-coronal",
                    "+dorsal",
                    "+high",
                    "-low",
                    "-back",
                    "-round",
                ],
            ),
            featured(
                "ph_u",
                "u",
                SegmentKind::Vowel,
                &[
                    "+syllabic",
                    "-consonantal",
                    "+sonorant",
                    "+approximant",
                    "+continuant",
                    "-nasal",
                    "-lateral",
                    "-trill",
                    "+voice",
                    "+labial",
                    "-coronal",
                    "+dorsal",
                    "+high",
                    "-low",
                    "+back",
                    "+round",
                ],
            ),
        ])
    }

    #[test]
    fn a_sound_inventory_reports_no_errors() {
        let report = tiny_inventory().validate();
        assert!(report.is_ok(), "unexpected errors: {report}");
    }

    #[test]
    fn an_empty_inventory_is_an_error() {
        let report = PhonemeInventory::new().validate();
        assert!(!report.is_ok());
        assert_eq!(report.errors().next().unwrap().code, "empty");
    }

    #[test]
    fn duplicate_ids_are_caught() {
        let inventory = PhonemeInventory::from_phonemes([
            Phoneme::new("ph_p", "p", SegmentKind::Consonant),
            Phoneme::new("ph_p", "b", SegmentKind::Consonant),
            Phoneme::new("ph_a", "a", SegmentKind::Vowel),
        ]);
        let report = inventory.validate();
        assert!(
            report.errors().any(|i| i.code == "duplicate_id"),
            "{report}"
        );
    }

    #[test]
    fn duplicate_ipa_forms_are_caught() {
        let inventory = PhonemeInventory::from_phonemes([
            Phoneme::new("ph_p1", "p", SegmentKind::Consonant),
            Phoneme::new("ph_p2", "p", SegmentKind::Consonant),
            Phoneme::new("ph_a", "a", SegmentKind::Vowel),
        ]);
        let report = inventory.validate();
        assert!(
            report.errors().any(|i| i.code == "duplicate_ipa"),
            "{report}"
        );
    }

    #[test]
    fn an_inventory_with_no_vowels_cannot_form_a_syllable() {
        let inventory = PhonemeInventory::from_phonemes([
            Phoneme::new("ph_p", "p", SegmentKind::Consonant),
            Phoneme::new("ph_t", "t", SegmentKind::Consonant),
        ]);
        let report = inventory.validate();
        assert!(report.errors().any(|i| i.code == "no_nucleus"), "{report}");
    }

    #[test]
    fn a_lopsided_inventory_warns_but_stays_valid() {
        // Every consonant carries the same full bundle: that trips the
        // `identical_features` *Warning*, which is exactly the point — a
        // speculative design may be odd in several ways at once and still valid.
        let mut phonemes: Vec<_> = (0..60)
            .map(|n| {
                featured(
                    PhonemeId::sequential(n).as_str(),
                    &format!("c{n}"),
                    SegmentKind::Consonant,
                    &[
                        "-syllabic",
                        "+consonantal",
                        "-sonorant",
                        "-approximant",
                        "-continuant",
                        "-nasal",
                        "-lateral",
                        "-trill",
                        "-voice",
                        "-labial",
                        "+coronal",
                        "-dorsal",
                    ],
                )
            })
            .collect();
        phonemes.push(full_a());

        let report = PhonemeInventory::from_phonemes(phonemes).validate();
        assert!(
            report.is_ok(),
            "a speculative design must not be rejected outright: {report}"
        );
        assert!(
            report.warnings().any(|i| i.code == "lopsided_inventory"),
            "{report}"
        );
    }

    #[test]
    fn non_positive_weights_are_rejected() {
        let inventory = PhonemeInventory::from_phonemes([
            Phoneme::new("ph_p", "p", SegmentKind::Consonant).with_weight(0),
            Phoneme::new("ph_a", "a", SegmentKind::Vowel),
        ]);
        let report = inventory.validate();
        assert!(report.errors().any(|i| i.code == "bad_weight"), "{report}");
    }

    // --- M7: the plausibility size warnings and the rarity band ---

    const C_BUNDLE: &[&str] = &[
        "-syllabic",
        "+consonantal",
        "-sonorant",
        "-approximant",
        "-continuant",
        "-nasal",
        "-lateral",
        "-trill",
        "-voice",
        "-labial",
        "+coronal",
        "-dorsal",
    ];
    const V_BUNDLE: &[&str] = &[
        "+syllabic",
        "-consonantal",
        "+sonorant",
        "+approximant",
        "+continuant",
        "-nasal",
        "-lateral",
        "-trill",
        "+voice",
        "-labial",
        "-coronal",
        "+dorsal",
        "-high",
        "+low",
        "+back",
        "-round",
    ];

    /// An inventory of `c` consonants and `v` vowels, each fully featured (so the
    /// only issues are the plausibility ones under test). Ids/ipa are distinct.
    fn sized(c: usize, v: usize) -> PhonemeInventory {
        let mut phonemes = Vec::new();
        for i in 0..c {
            phonemes.push(featured(
                &format!("ph_c{i}"),
                &format!("c{i}"),
                SegmentKind::Consonant,
                C_BUNDLE,
            ));
        }
        for i in 0..v {
            phonemes.push(featured(
                &format!("ph_v{i}"),
                &format!("v{i}"),
                SegmentKind::Vowel,
                V_BUNDLE,
            ));
        }
        PhonemeInventory::from_phonemes(phonemes)
    }

    #[test]
    fn an_eighty_consonant_inventory_warns_about_its_size_but_stays_valid() {
        let report = sized(80, 2).validate();
        assert!(
            report.is_ok(),
            "a weird-but-well-formed language must still validate (§17): {report}"
        );
        assert!(
            report
                .warnings()
                .any(|i| i.code == "large_consonant_inventory"),
            "an 80-consonant inventory earns a size warning: {report}"
        );
    }

    #[test]
    fn a_huge_vowel_inventory_warns_but_stays_valid() {
        let report = sized(4, 20).validate();
        assert!(report.is_ok(), "{report}");
        assert!(
            report.warnings().any(|i| i.code == "large_vowel_inventory"),
            "20 vowels earns a size warning: {report}"
        );
    }

    #[test]
    fn a_two_vowel_system_is_not_warned_on_its_own() {
        // 10C/2V: ratio 5:1, not lopsided, and a two-vowel system is attested.
        let report = sized(10, 2).validate();
        assert!(
            !report
                .issues
                .iter()
                .any(|i| i.code == "large_vowel_inventory"),
            "a small vowel count is not policed (§17): {report}"
        );
    }

    #[test]
    fn the_reference_sized_inventory_trips_no_size_warning() {
        let report = sized(10, 5).validate();
        for code in ["large_consonant_inventory", "large_vowel_inventory"] {
            assert!(
                !report.issues.iter().any(|i| i.code == code),
                "10C/5V must trip no size warning, saw {code}: {report}"
            );
        }
    }

    #[test]
    fn the_rarity_band_is_rare_exactly_when_a_size_warning_fires() {
        // The projection guard: the band summarises the same checks.
        let size_codes = [
            "large_consonant_inventory",
            "large_vowel_inventory",
            "lopsided_inventory",
            "no_consonants",
            "very_small_inventory",
        ];
        let fired = |inv: &PhonemeInventory| {
            let report = inv.validate();
            report
                .issues
                .iter()
                .any(|i| size_codes.contains(&i.code.as_str()))
        };

        // The invariant must hold in BOTH directions across every boundary,
        // including the degenerate ones `validate` handles specially.
        let cases: &[(PhonemeInventory, bool)] = &[
            (sized(80, 2), true),  // Rare: large_consonant + lopsided fire
            (sized(4, 20), true),  // Rare: large_vowel fires
            (sized(10, 5), false), // the reference: not Rare, nothing fires
            // Boundaries: at the constant, not over it.
            (sized(45, 5), false),
            (sized(46, 5), true),
            // Empty inventory: `validate` early-returns with only the `empty`
            // Error, so no size code fires — the band must not be Rare.
            (sized(0, 0), false),
            // Vowelless (10C/0V): only the `no_nucleus` Error, no size code — not
            // Rare.
            (sized(10, 0), false),
        ];
        for (inv, expect_rare) in cases {
            let is_rare = inv.rarity() == Rarity::Rare;
            assert_eq!(
                is_rare,
                *expect_rare,
                "band/warning disagree for {}C/{}V: rare={is_rare}, warning={}",
                inv.consonants().count(),
                inv.vowels().count(),
                fired(inv),
            );
            // The projection: Rare exactly when a size warning fired.
            assert_eq!(is_rare, fired(inv), "Rare must ⟺ a size warning firing");
        }
    }

    // --- M1: features, candidates, and the new checks ---

    fn featured(id: &str, ipa: &str, kind: SegmentKind, tokens: &[&str]) -> Phoneme {
        let bundle = crate::FeatureBundle::try_from(
            tokens.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
        )
        .expect("valid feature list");
        Phoneme::new(id, ipa, kind).with_features(bundle)
    }

    /// A minimal but fully-specified /t/, for tests that need one valid segment.
    fn full_t() -> Phoneme {
        featured(
            "ph_t",
            "t",
            SegmentKind::Consonant,
            &[
                "-syllabic",
                "+consonantal",
                "-sonorant",
                "-approximant",
                "-continuant",
                "-nasal",
                "-lateral",
                "-trill",
                "-voice",
                "-labial",
                "+coronal",
                "-dorsal",
            ],
        )
    }

    fn full_a() -> Phoneme {
        featured(
            "ph_a",
            "a",
            SegmentKind::Vowel,
            &[
                "+syllabic",
                "-consonantal",
                "+sonorant",
                "+approximant",
                "+continuant",
                "-nasal",
                "-lateral",
                "-trill",
                "+voice",
                "-labial",
                "-coronal",
                "+dorsal",
                "-high",
                "+low",
                "+back",
                "-round",
            ],
        )
    }

    #[test]
    fn a_fully_specified_inventory_reports_no_feature_issues() {
        let report = PhonemeInventory::from_phonemes([full_t(), full_a()]).validate();
        assert!(
            !report.issues.iter().any(|i| i.code.contains("feature")),
            "{report}"
        );
    }

    #[test]
    fn a_phoneme_with_no_features_is_an_error_once_a_rule_engine_exists() {
        // The escalation promised at M1 ("this becomes an Error in M3") landing.
        // The file still LOADS — `DESIGN.md`'s constraint is about loading — and
        // still generates, via `generation_blocking`; but `validate` now calls it
        // what it is: a segment no rule can ever match.
        let inventory = PhonemeInventory::from_phonemes([
            Phoneme::new("ph_t", "t", SegmentKind::Consonant),
            full_a(),
        ]);
        let report = inventory.validate();
        assert!(
            report.errors().any(|i| i.code == "features_unspecified"),
            "{report}"
        );
    }

    /// One clear message beats twelve. Guards the early return in `check_features`.
    #[test]
    fn a_phoneme_with_no_features_reports_once_not_twelve_times() {
        let inventory =
            PhonemeInventory::from_phonemes([Phoneme::new("ph_t", "t", SegmentKind::Consonant)]);
        let report = inventory.validate();
        assert_eq!(
            report
                .issues
                .iter()
                .filter(|i| i.code == "features_unspecified")
                .count(),
            1,
            "one clear message, not twelve: {report}"
        );
        assert_eq!(
            report
                .issues
                .iter()
                .filter(|i| i.code == "missing_required_feature")
                .count(),
            0,
            "{report}"
        );
    }

    #[test]
    fn a_phoneme_missing_a_required_feature_is_an_error() {
        // Everything but `voice`.
        let partial = featured(
            "ph_t",
            "t",
            SegmentKind::Consonant,
            &[
                "-syllabic",
                "+consonantal",
                "-sonorant",
                "-approximant",
                "-continuant",
                "-nasal",
                "-lateral",
                "-trill",
                "-labial",
                "+coronal",
                "-dorsal",
            ],
        );
        let report = PhonemeInventory::from_phonemes([partial, full_a()]).validate();
        let issue = report
            .errors()
            .find(|i| i.code == "missing_required_feature")
            .unwrap_or_else(|| panic!("expected the error: {report}"));
        assert!(issue.message.contains("voice"), "{}", issue.message);
    }

    /// A `[+dorsal]` segment must answer height, backness and rounding.
    #[test]
    fn a_dorsal_segment_missing_height_is_an_error() {
        let mut k = full_t();
        k.id = "ph_k".into();
        k.ipa = "k".into();
        k.features.set(crate::Feature::Coronal, crate::Sign::Minus);
        k.features.set(crate::Feature::Dorsal, crate::Sign::Plus);
        let report = PhonemeInventory::from_phonemes([k, full_a()]).validate();
        assert!(
            report
                .errors()
                .any(|i| i.code == "missing_required_feature" && i.message.contains("high")),
            "{report}"
        );
    }

    /// A plain alveolar legitimately has no rounding value; that must not error.
    #[test]
    fn a_non_dorsal_non_labial_segment_needs_no_rounding_value() {
        let report = PhonemeInventory::from_phonemes([full_t(), full_a()]).validate();
        assert!(report.is_ok(), "{report}");
    }

    #[test]
    fn two_phonemes_with_identical_features_warn_but_stay_valid() {
        let mut twin = full_t();
        twin.id = "ph_t2".into();
        twin.ipa = "t̪".into();
        let report = PhonemeInventory::from_phonemes([full_t(), twin, full_a()]).validate();
        assert!(report.is_ok(), "{report}");
        assert!(
            report.warnings().any(|i| i.code == "identical_features"),
            "{report}"
        );
    }

    #[test]
    fn identical_feature_reports_are_ordered_deterministically() {
        let mut twin = full_t();
        twin.id = "ph_t2".into();
        twin.ipa = "t̪".into();

        let forward = PhonemeInventory::from_phonemes([full_t(), twin.clone(), full_a()]);
        let backward = PhonemeInventory::from_phonemes([twin, full_t(), full_a()]);

        let codes = |inv: &PhonemeInventory| -> Vec<String> {
            inv.validate()
                .issues
                .iter()
                .filter(|i| i.code == "identical_features")
                .filter_map(|i| i.subject.clone())
                .collect()
        };
        assert_eq!(codes(&forward), codes(&backward));
    }

    #[test]
    fn featureless_phonemes_do_not_count_as_identical_to_each_other() {
        let inventory = PhonemeInventory::from_phonemes([
            Phoneme::new("ph_p", "p", SegmentKind::Consonant),
            Phoneme::new("ph_t", "t", SegmentKind::Consonant),
            full_a(),
        ]);
        let report = inventory.validate();
        assert!(
            !report.issues.iter().any(|i| i.code == "identical_features"),
            "empty bundles are a separate, already-reported problem: {report}"
        );
    }

    #[test]
    fn a_vowel_slot_segment_that_is_not_syllabic_warns() {
        let mut odd = full_t();
        odd.kind = SegmentKind::Vowel;
        let report = PhonemeInventory::from_phonemes([odd]).validate();
        assert!(
            report.warnings().any(|i| i.code == "nucleus_not_syllabic"),
            "{report}"
        );
    }

    /// Syllabic nasals are real; the reverse asymmetry must not fire.
    #[test]
    fn a_consonant_slot_segment_that_is_syllabic_is_not_flagged() {
        let mut syllabic_nasal = full_t();
        syllabic_nasal
            .features
            .set(crate::Feature::Syllabic, crate::Sign::Plus);
        let report = PhonemeInventory::from_phonemes([syllabic_nasal, full_a()]).validate();
        assert!(
            !report
                .issues
                .iter()
                .any(|i| i.code == "nucleus_not_syllabic"),
            "{report}"
        );
    }

    /// Rounding is a labial gesture. A `[+round -labial]` segment would validate
    /// clean and then escape every `[+labial]` rule in M3 — a labialised /kʷ/
    /// authored that way would silently not be labial.
    #[test]
    fn a_round_segment_that_is_not_labial_is_flagged() {
        let mut labialised_velar = full_t();
        labialised_velar.id = "ph_kw".into();
        labialised_velar.ipa = "kʷ".into();
        for (feature, sign) in [
            (crate::Feature::Coronal, crate::Sign::Minus),
            (crate::Feature::Dorsal, crate::Sign::Plus),
            (crate::Feature::High, crate::Sign::Plus),
            (crate::Feature::Low, crate::Sign::Minus),
            (crate::Feature::Back, crate::Sign::Plus),
            (crate::Feature::Round, crate::Sign::Plus),
        ] {
            labialised_velar.features.set(feature, sign);
        }
        // `labial` is still Minus, inherited from /t/ — the mistake being caught.
        let report = PhonemeInventory::from_phonemes([labialised_velar, full_a()]).validate();
        assert!(
            report.warnings().any(|i| i.code == "round_without_labial"),
            "{report}"
        );
    }

    #[test]
    fn a_properly_labialised_segment_is_not_flagged() {
        let report = PhonemeInventory::from_phonemes([full_t(), full_a()]).validate();
        assert!(
            !report
                .issues
                .iter()
                .any(|i| i.code == "round_without_labial"),
            "{report}"
        );
    }

    #[test]
    fn weights_summing_past_u32_max_are_an_error_before_generation() {
        let inventory = PhonemeInventory::from_phonemes([
            Phoneme::new("ph_p", "p", SegmentKind::Consonant).with_weight(u32::MAX),
            Phoneme::new("ph_t", "t", SegmentKind::Consonant).with_weight(2),
            full_a(),
        ]);
        let report = inventory.validate();
        assert!(
            report.errors().any(|i| i.code == "weight_sum_overflow"),
            "{report}"
        );
    }

    #[test]
    fn candidates_return_ids_and_weights_in_authored_order() {
        let inventory = PhonemeInventory::from_phonemes([
            Phoneme::new("ph_p", "p", SegmentKind::Consonant).with_weight(30),
            Phoneme::new("ph_a", "a", SegmentKind::Vowel).with_weight(60),
            Phoneme::new("ph_t", "t", SegmentKind::Consonant).with_weight(50),
        ]);
        let (ids, weights) = inventory.candidates(SegmentKind::Consonant);
        assert_eq!(
            ids,
            [PhonemeId::new("ph_p"), PhonemeId::new("ph_t")],
            "authored order, not sorted"
        );
        assert_eq!(weights, [30, 50]);

        let (vowel_ids, vowel_weights) = inventory.candidates(SegmentKind::Vowel);
        assert_eq!(vowel_ids, [PhonemeId::new("ph_a")]);
        assert_eq!(vowel_weights, [60]);
    }

    #[test]
    fn validation_collects_every_problem_not_just_the_first() {
        let inventory = PhonemeInventory::from_phonemes([
            Phoneme::new("ph_p", "", SegmentKind::Consonant),
            Phoneme::new("ph_p", "t", SegmentKind::Consonant),
        ]);
        let report = inventory.validate();
        // empty_ipa + duplicate_id + no_nucleus — one pass should surface all three.
        assert!(report.errors().any(|i| i.code == "empty_ipa"), "{report}");
        assert!(
            report.errors().any(|i| i.code == "duplicate_id"),
            "{report}"
        );
        assert!(report.errors().any(|i| i.code == "no_nucleus"), "{report}");
    }

    #[test]
    fn lookup_finds_phonemes_by_id_and_reports_misses() {
        let inventory = tiny_inventory();
        assert_eq!(inventory.get(&PhonemeId::new("ph_k")).unwrap().ipa, "k");
        assert!(inventory.get(&PhonemeId::new("ph_zzz")).is_none());
        assert!(inventory.require(&PhonemeId::new("ph_zzz")).is_err());
    }

    #[test]
    fn kind_filters_partition_the_inventory() {
        let inventory = tiny_inventory();
        assert_eq!(inventory.consonants().count(), 3);
        assert_eq!(inventory.vowels().count(), 3);
        assert_eq!(
            inventory.consonants().count() + inventory.vowels().count(),
            inventory.len()
        );
    }

    #[test]
    fn authored_order_is_preserved() {
        let inventory = tiny_inventory();
        let ipas: Vec<_> = inventory.iter().map(|p| p.ipa.as_str()).collect();
        assert_eq!(ipas, ["p", "t", "k", "a", "i", "u"]);
    }
}
