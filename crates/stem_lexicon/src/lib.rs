//! Lexicon: words, their forms, and their ancestry.
//!
//! - [`concept`] — the built-in comparison list: what two languages are compared *at*.
//! - [`word`] — one entry in one language.
//! - [`lexicon`] — the ordered collection, and its validation.
//! - [`build`] — seeding a proto-lexicon from the concept list.
//!
//! # The invariant that matters
//!
//! > **For any two entries `a` and `b` in any two lexicons of one family,
//! > `a.cognate_set == b.cognate_set` if and only if `a` and `b` descend by
//! > unbroken inheritance from one and the same entry of that family's
//! > proto-lexicon.**
//!
//! This is the thread that ties `*takala` to Coastal `taal` and Highland `tazal`;
//! break it and the whole comparative view collapses (`DESIGN.md` §8.6,
//! `DESIGN.md`). Three corollaries, all checkable today:
//!
//! 1. A [`stem_core::CognateSetId`] is **never a function of the word's form.**
//!    Forms change under every rule; a hashed form would reassign cognacy at each
//!    one — and `*takala` → `taal` / `tazal` must stay one set *precisely because*
//!    the forms diverged.
//! 2. It is **never minted from a bare per-language counter.** A daughter's counter
//!    restarts at 1 and would reuse its parent's strings for different words.
//! 3. It is **never derived from the concept.** Two synonyms in one language share
//!    a concept and must be different sets; and after M9's drift, a set named
//!    `cog_x_NOSE` whose reflex means "beak" is actively false.
//!
//! **What M4's fork must therefore do is copy `cognate_set` verbatim and never
//! mint.** That is the entire M4 obligation and it is one line of the fork.
//! [`build::scoped_cognate_set`] is the only minting site in the workspace.
//!
//! # Concept and cognate set are different identities
//!
//! At M2 they are in exact bijection and a future reader will want to delete one.
//! They must not. They diverge the moment M4 lands — a daughter's concept may drift
//! under M9 while its cognate set cannot change — and the moment synonyms land, two
//! entries sharing one concept with two cognate sets. Latin *caput* "head" and
//! French *chef* "chief" share a cognate set and not a concept.

pub mod build;
pub mod concept;
pub mod derivation;
pub mod environment;
pub mod lexicon;
pub mod morpheme;
pub mod semantics;
pub mod trace;
pub mod word;

pub use build::{authored_word, build_proto_lexicon, build_shaped_lexicon, scoped_cognate_set};
pub use concept::{
    CONCEPT_COUNT, CONCEPTS, Concept, ConceptKey, Meaning, PRE_M13_CONCEPT_COUNT, PartOfSpeech,
    ProjectConcept, SWADESH_COUNT, meanings,
};
pub use derivation::{
    BaseRef, CompoundPair, DerivationPattern, Formation, check_against_derivations, derive,
};
pub use environment::{
    Absence, CultureTrait, Elaboration, EnvironmentProfile, LARGE_VOCABULARY_GAP, Salience,
    check_against_environment, salience, shaping, shaping_counts,
};
pub use lexicon::{Lexicon, check_against_concepts, check_against_inventory, is_portable_id};
pub use morpheme::{
    AllomorphSet, HIGH_ALLOMORPH_COUNT, Morpheme, MorphemeRef, MorphemeRole, Morphology, Paradigm,
    ParadigmCell, compose, inflect, morphological_irregularity,
};
pub use semantics::{
    DriftEvent, DriftMechanism, DriftOutcome, DriftSet, LONG_SENSE_CHAIN, SemanticNode,
    SemanticSpace, SenseChain, SenseHistory, SenseRef, SenseShift, apply_drift,
    check_against_semantics, check_drift_against_language, sense_chains,
};
pub use trace::{
    BlockReason, BlockedSite, Derivation, RuleApplication, SiteTrace, SymbolResolution,
};
pub use word::{WordEntry, WordSource};

#[cfg(test)]
mod tests {
    use super::*;
    use stem_core::{CognateSetId, LanguageId, RngDomain, Validate, WordId, rng_for};
    use stem_phonology::{
        Phoneme, PhonemeInventory, Phonotactics, Root, RootGenerator, SegmentKind, Syllable,
        WeightedSyllableCount, WeightedTemplate,
    };

    fn inventory() -> PhonemeInventory {
        PhonemeInventory::from_phonemes([
            Phoneme::new("ph_t", "t", SegmentKind::Consonant).with_weight(50),
            Phoneme::new("ph_k", "k", SegmentKind::Consonant).with_weight(45),
            Phoneme::new("ph_m", "m", SegmentKind::Consonant).with_weight(35),
            Phoneme::new("ph_a", "a", SegmentKind::Vowel).with_weight(60),
            Phoneme::new("ph_i", "i", SegmentKind::Vowel).with_weight(40),
        ])
    }

    fn phonotactics() -> Phonotactics {
        Phonotactics {
            templates: vec![
                WeightedTemplate::new("CV").with_weight(45),
                WeightedTemplate::new("CVC").with_weight(35),
            ],
            syllables_per_root: vec![
                WeightedSyllableCount::new(1).with_weight(25),
                WeightedSyllableCount::new(2).with_weight(55),
            ],
        }
    }

    fn build(count: usize, seed: u64) -> Lexicon {
        build_proto_lexicon(
            &LanguageId::new("proto_asterian"),
            &inventory(),
            &phonotactics(),
            &meanings(&[])[..count],
            seed,
        )
        .expect("the test language generates")
    }

    // --- ROADMAP M2's acceptance criteria ---

    #[test]
    fn every_generated_entry_has_a_stable_word_id_and_cognate_set_id() {
        let lexicon = build(CONCEPT_COUNT, 42);
        assert_eq!(lexicon.len(), CONCEPT_COUNT);
        for (i, entry) in lexicon.iter().enumerate() {
            assert_eq!(entry.id, WordId::sequential(i + 1));
            assert_eq!(
                entry.cognate_set,
                CognateSetId::new(format!("cog_proto_asterian_{:04}", i + 1))
            );
            assert!(!entry.id.is_empty() && !entry.cognate_set.is_empty());
        }
    }

    #[test]
    fn building_a_lexicon_twice_from_one_seed_produces_identical_entries() {
        assert_eq!(build(CONCEPT_COUNT, 42), build(CONCEPT_COUNT, 42));
    }

    #[test]
    fn a_different_seed_produces_a_different_lexicon() {
        assert_ne!(build(CONCEPT_COUNT, 1), build(CONCEPT_COUNT, 2));
    }

    /// The draw contract: nothing before entry N depends on how many come after.
    #[test]
    fn building_over_fewer_concepts_is_a_prefix_of_building_over_more() {
        let few = build(25, 7);
        let many = build(CONCEPT_COUNT, 7);
        assert_eq!(few.len(), 25);
        for (a, b) in few.iter().zip(many.iter()) {
            assert_eq!(a, b);
        }
    }

    #[test]
    fn every_generated_entry_has_a_distinct_cognate_set() {
        let lexicon = build(CONCEPT_COUNT, 42);
        let sets: std::collections::BTreeSet<&str> =
            lexicon.iter().map(|e| e.cognate_set.as_str()).collect();
        assert_eq!(sets.len(), lexicon.len());
    }

    #[test]
    fn every_generated_entry_names_its_concept_and_takes_its_part_of_speech() {
        let lexicon = build(CONCEPT_COUNT, 42);
        for (entry, concept) in lexicon.iter().zip(CONCEPTS) {
            assert_eq!(entry.concept.as_ref().unwrap().as_str(), concept.key);
            assert_eq!(entry.part_of_speech, concept.part_of_speech);
            assert_eq!(entry.display_gloss(), Some(concept.gloss));
            assert!(entry.glosses.is_empty(), "the concept supplies the gloss");
        }
    }

    #[test]
    fn a_generated_lexicon_validates_cleanly() {
        let lexicon = build(CONCEPT_COUNT, 42);
        let report = lexicon.validate();
        assert!(report.is_ok(), "{report}");
        let cross = check_against_inventory(&lexicon, &inventory());
        assert!(cross.is_ok(), "{cross}");
    }

    #[test]
    fn every_generated_segment_comes_from_the_inventory() {
        let inventory = inventory();
        for entry in build(CONCEPT_COUNT, 3).iter() {
            for id in entry.segments() {
                assert!(inventory.get(id).is_some(), "{id} escaped the inventory");
            }
        }
    }

    // --- The cognate-set invariant ---

    /// Proves the mint rule is fork-independent **without building forking**: two
    /// hand-built daughters that copied their parent's ids agree everywhere.
    #[test]
    fn two_hand_built_daughters_of_one_proto_share_every_cognate_set_id() {
        let proto = build(20, 42);

        // What M4's fork must do: copy `cognate_set` verbatim, change the forms.
        let daughter = |suffix: &str| -> Lexicon {
            Lexicon::from_entries(proto.iter().map(|e| {
                let mut copy = e.clone();
                copy.glosses = vec![format!("{} ({suffix})", e.display_gloss().unwrap())];
                copy
            }))
        };

        let coastal = daughter("coastal");
        let highland = daughter("highland");

        for entry in proto.iter() {
            let in_coastal = coastal.by_cognate_set(&entry.cognate_set);
            let in_highland = highland.by_cognate_set(&entry.cognate_set);
            assert!(
                in_coastal.is_some() && in_highland.is_some(),
                "cognate set {} did not survive the fork",
                entry.cognate_set
            );
        }
    }

    /// They are in bijection at M2 and a future reader will want to collapse them.
    /// Latin *caput* "head" → French *chef* "chief": same cognate set, different
    /// concept. The types must already allow it.
    #[test]
    fn a_cognate_set_and_a_concept_are_independent_identities() {
        let entry = WordEntry {
            id: WordId::new("w_0001"),
            concept: Some(ConceptKey::new("STAR")),
            phonemic_form: Root {
                syllables: vec![Syllable {
                    pattern: "CV".to_owned(),
                    segments: vec![
                        stem_core::PhonemeId::new("ph_t"),
                        stem_core::PhonemeId::new("ph_a"),
                    ],
                    stress: None,
                }],
            },
            glosses: Vec::new(),
            part_of_speech: PartOfSpeech::Noun,
            // Deliberately NOT STAR's ordinal.
            cognate_set: CognateSetId::new("cog_proto_asterian_0099"),
            source: WordSource::Authored,
            trace: None,
            morphemes: Vec::new(),
            bases: Vec::new(),
            senses: Vec::new(),
            sense_history: None,
        };
        let text = ron::ser::to_string(&entry).expect("serialise");
        let back: WordEntry = ron::from_str(&text).expect("deserialise");
        assert_eq!(back, entry);
        assert_eq!(back.concept.unwrap().as_str(), "STAR");
        assert_eq!(back.cognate_set.as_str(), "cog_proto_asterian_0099");
    }

    /// The id must decode even when the language id itself contains underscores
    /// and digits — split at the LAST underscore.
    #[test]
    fn a_cognate_set_id_decodes_uniquely_to_its_language_and_ordinal() {
        for language in ["proto_asterian", "a", "a_0001", "x-9_z", "0"] {
            let id = scoped_cognate_set(&LanguageId::new(language), 2);
            let text = id.as_str();
            let (head, ordinal) = text.rsplit_once('_').expect("an ordinal is present");
            assert_eq!(ordinal, "0002");
            assert_eq!(head.strip_prefix("cog_").expect("the prefix"), language);
        }
    }

    /// The invariant is a naming rule, so it is defended by reading the sources
    /// rather than by runtime indirection. Crude, and honest about being so.
    ///
    /// This scan covers `stem_lexicon`'s own non-test modules. Every *other*
    /// crate that could mint carries its own sibling scan — `stem_genome`'s
    /// `stem_genome_never_mints_a_cognate_set` is the first — because
    /// `include_str!` cannot reach across a crate boundary (`docs/adr/0008`
    /// corrects DESIGN.md's earlier "the whole workspace" phrasing). `trace.rs`
    /// is on this list from M4: M3 added it and it must be proven inert too.
    #[test]
    fn only_proto_lexicon_construction_mints_a_cognate_set() {
        let sources = [
            ("build.rs", include_str!("build.rs")),
            ("lexicon.rs", include_str!("lexicon.rs")),
            ("word.rs", include_str!("word.rs")),
            ("concept.rs", include_str!("concept.rs")),
            ("trace.rs", include_str!("trace.rs")),
            // M8: `inflect` mints a set per cell, but only ever via
            // `scoped_cognate_set` — never a bare `CognateSetId::new`.
            ("morpheme.rs", include_str!("morpheme.rs")),
            // M9: drift rewrites a word's MEANING and must never touch its
            // ancestry — the star→omen reflex keeps its set, which is the whole
            // acceptance. This module must not name `CognateSetId` at all.
            ("semantics.rs", include_str!("semantics.rs")),
        ];
        for (name, src) in sources {
            for (n, line) in src.lines().enumerate() {
                let is_call = line.contains("CognateSetId::new")
                    && !line.trim_start().starts_with("//")
                    && !line.trim_start().starts_with("///");
                if is_call {
                    assert_eq!(
                        name,
                        "build.rs",
                        "{name}:{} mints a CognateSetId; only `scoped_cognate_set` may",
                        n + 1
                    );
                }
            }
        }
    }

    // --- Validation ---

    fn one_entry(concept: Option<&str>, glosses: Vec<String>) -> Lexicon {
        Lexicon::from_entries([WordEntry {
            id: WordId::new("w_0001"),
            concept: concept.map(ConceptKey::new),
            phonemic_form: Root {
                syllables: vec![Syllable {
                    pattern: "CV".to_owned(),
                    segments: vec![
                        stem_core::PhonemeId::new("ph_t"),
                        stem_core::PhonemeId::new("ph_a"),
                    ],
                    stress: None,
                }],
            },
            glosses,
            part_of_speech: PartOfSpeech::Noun,
            cognate_set: CognateSetId::new("cog_x_0001"),
            source: WordSource::Authored,
            trace: None,
            morphemes: Vec::new(),
            bases: Vec::new(),
            senses: Vec::new(),
            sense_history: None,
        }])
    }

    // --- by_meaning: the M5 meaning→word resolver ---
    //
    // These live here, not in `lexicon.rs`, because the mint scan
    // `only_proto_lexicon_construction_mints_a_cognate_set` hard-lists
    // `lexicon.rs` and does not exempt `#[cfg(test)]`, so a `CognateSetId::new`
    // in a `lexicon.rs` test would fail it.

    fn entry(id: &str, concept: Option<&str>, glosses: &[&str]) -> WordEntry {
        WordEntry {
            id: WordId::new(id),
            concept: concept.map(ConceptKey::new),
            phonemic_form: Root {
                syllables: vec![Syllable {
                    pattern: "CV".to_owned(),
                    segments: vec![
                        stem_core::PhonemeId::new("ph_t"),
                        stem_core::PhonemeId::new("ph_a"),
                    ],
                    stress: None,
                }],
            },
            glosses: glosses.iter().map(|g| (*g).to_owned()).collect(),
            part_of_speech: PartOfSpeech::Noun,
            cognate_set: CognateSetId::new(format!("cog_x_{id}")),
            source: WordSource::Authored,
            trace: None,
            morphemes: Vec::new(),
            bases: Vec::new(),
            senses: Vec::new(),
            sense_history: None,
        }
    }

    #[test]
    fn by_meaning_resolves_a_gloss_override_not_just_the_concept() {
        // The fixture's `*rekan`: concept MAN, gloss override "king".
        let lex = one_entry(Some("MAN"), vec!["king".to_owned()]);
        assert_eq!(
            lex.by_meaning("king").len(),
            1,
            "a gloss override must be found by the meaning it displays"
        );
        assert!(
            lex.by_meaning("man").is_empty(),
            "the underlying concept gloss is shadowed by the override, so `man` finds nothing"
        );
    }

    #[test]
    fn by_meaning_uses_the_concept_gloss_when_there_is_no_override() {
        // MOTHER *mikala carries no override, so it resolves via its concept gloss.
        let lex = one_entry(Some("MOTHER"), vec![]);
        assert_eq!(
            lex.by_meaning("mother").len(),
            1,
            "a word with no override resolves through its concept's gloss"
        );
    }

    #[test]
    fn by_meaning_is_case_insensitive() {
        let lex = one_entry(Some("STAR"), vec![]);
        for token in ["star", "STAR", "Star"] {
            assert_eq!(lex.by_meaning(token).len(), 1, "`{token}` must resolve");
        }
    }

    #[test]
    fn by_meaning_returns_every_synonym_in_stored_order() {
        let lex = Lexicon::from_entries([
            entry("w_0001", Some("STAR"), &["star"]),
            entry("w_0002", None, &["star"]), // a synonym, later in stored order
        ]);
        let hits = lex.by_meaning("star");
        assert_eq!(hits.len(), 2, "both synonyms are returned");
        assert_eq!(
            hits[0].id.as_str(),
            "w_0001",
            "stored order: the first is first"
        );
    }

    #[test]
    fn by_meaning_of_an_absent_meaning_is_empty() {
        let lex = one_entry(Some("STAR"), vec![]);
        assert!(lex.by_meaning("dragon").is_empty());
    }

    #[test]
    fn a_misspelled_concept_key_warns_and_suggests_the_nearest_real_one() {
        // `unknown_concept` moved to the context-taking check at M12: from inside a
        // bare `Lexicon` an invented key and a project-declared one look identical.
        let lexicon = one_entry(Some("NOES"), vec!["nose".to_owned()]);
        assert!(lexicon.validate().is_ok(), "unusual is not broken");
        let report = check_against_concepts(&lexicon, &[]);
        let issue = report
            .warnings()
            .find(|i| i.code == "unknown_concept")
            .unwrap_or_else(|| panic!("{report}"));
        assert!(issue.message.contains("NOSE"), "{}", issue.message);
    }

    #[test]
    fn a_word_with_an_unknown_concept_but_its_own_gloss_stays_valid() {
        let lexicon = one_entry(Some("OBSIDIAN"), vec!["black glass".to_owned()]);
        let report = check_against_concepts(&lexicon, &[]);
        assert!(report.is_ok(), "{report}");
        assert!(report.warnings().any(|i| i.code == "unknown_concept"));
    }

    /// **ROADMAP M12.** A key the *project* declares is a known meaning, and must
    /// not be reported as an invention.
    #[test]
    fn a_project_declared_concept_is_not_reported_as_unknown() {
        let declared = ProjectConcept {
            key: ConceptKey::new("OBSIDIAN"),
            gloss: "black glass".to_owned(),
            part_of_speech: PartOfSpeech::Noun,
            note: String::new(),
        };
        let lexicon = one_entry(Some("OBSIDIAN"), vec!["black glass".to_owned()]);
        let report = check_against_concepts(&lexicon, std::slice::from_ref(&declared));
        assert!(
            !report.issues.iter().any(|i| i.code == "unknown_concept"),
            "the project declares this meaning, so it is known: {report}"
        );
    }

    /// The paired guard for the gloss `build_proto_lexicon` writes onto a
    /// project-concept entry — the `stale_sense_gloss` discipline, for concepts.
    #[test]
    fn a_project_concept_whose_gloss_drifted_from_its_word_is_caught() {
        let declared = ProjectConcept {
            key: ConceptKey::new("OBSIDIAN"),
            gloss: "black glass".to_owned(),
            part_of_speech: PartOfSpeech::Noun,
            note: String::new(),
        };
        // The word says something else.
        let lexicon = one_entry(Some("OBSIDIAN"), vec!["volcanic rock".to_owned()]);
        let report = check_against_concepts(&lexicon, std::slice::from_ref(&declared));
        assert!(
            report.warnings().any(|i| i.code == "stale_project_gloss"),
            "{report}"
        );
    }

    /// **The defect M13 exposed.** M12 documented "the compiled meaning wins, so
    /// this declaration has no effect" and `meanings` chained unconditionally, so a
    /// shadowing declaration quietly coined a *second* word under the same key —
    /// two entries, one key, both glossed the same, and `by_meaning` returning both.
    ///
    /// Nothing hit it until the compiled list grew from 103 to 673 and landed on
    /// `fixtures/seafarers.ron`'s own `ICE`, `SAIL` and `OAR`. That is the real
    /// shape of this hazard: not an author reusing a key, but the built-in list
    /// growing under a language that had already declared the meaning — which will
    /// happen again at every future append.
    #[test]
    fn a_project_concept_shadowing_a_builtin_key_coins_no_second_word() {
        let shadowing = ProjectConcept {
            key: ConceptKey::new("STAR"),
            gloss: "a different star".to_owned(),
            part_of_speech: PartOfSpeech::Noun,
            note: String::new(),
        };
        let own = ProjectConcept {
            key: ConceptKey::new("OBSIDIAN"),
            gloss: "black glass".to_owned(),
            part_of_speech: PartOfSpeech::Noun,
            note: String::new(),
        };

        let declared = [shadowing, own];
        let ms = meanings(&declared);
        assert_eq!(
            ms.len(),
            CONCEPT_COUNT + 1,
            "only the non-shadowing declaration may add a meaning"
        );
        assert_eq!(
            ms.iter().filter(|m| m.key == "STAR").count(),
            1,
            "one key means one meaning, or the M5 join is ambiguous"
        );
        assert_eq!(ms.last().expect("a tail").key, "OBSIDIAN");
    }

    /// A project key that shadows a compiled one is reported: two meanings under one
    /// key would make every join ambiguous.
    #[test]
    fn a_project_concept_shadowing_a_builtin_key_is_reported() {
        let declared = ProjectConcept {
            key: ConceptKey::new("STAR"),
            gloss: "a different star".to_owned(),
            part_of_speech: PartOfSpeech::Noun,
            note: String::new(),
        };
        let report = check_against_concepts(&Lexicon::new(), std::slice::from_ref(&declared));
        assert!(
            report.warnings().any(|i| i.code == "shadows_builtin"),
            "{report}"
        );
    }

    /// **ROADMAP M12, the draw contract.** Declaring project concepts appends, so
    /// every word that was already coined keeps its form, id and cognate set.
    #[test]
    fn declaring_project_concepts_cannot_change_a_word_already_coined() {
        let extra: Vec<ProjectConcept> = ["TIDE", "KEEL", "HARBOR"]
            .iter()
            .map(|k| ProjectConcept {
                key: ConceptKey::new(*k),
                gloss: k.to_lowercase(),
                part_of_speech: PartOfSpeech::Noun,
                note: String::new(),
            })
            .collect();

        let base = meanings(&[]);
        let extended = meanings(&extra);
        assert_eq!(extended.len(), base.len() + 3);

        let coin = |ms: &[Meaning<'_>]| {
            build_proto_lexicon(&LanguageId::new("x"), &inventory(), &phonotactics(), ms, 42)
                .expect("coins")
        };
        let small = coin(&base);
        let big = coin(&extended);

        assert_eq!(big.len(), base.len() + 3, "three more words");
        for (a, b) in small.iter().zip(big.iter()) {
            assert_eq!(a, b, "an already-coined word moved");
        }
        // And the new ones carry their own gloss, since nothing compiled supplies it.
        let tide = big.iter().nth(base.len()).expect("the first project word");
        assert_eq!(tide.display_gloss(), Some("tide"));
    }

    #[test]
    fn a_word_with_no_resolvable_concept_and_no_gloss_is_an_error() {
        let report = one_entry(Some("OBSIDIAN"), Vec::new()).validate();
        assert!(report.errors().any(|i| i.code == "no_gloss"), "{report}");
    }

    #[test]
    fn a_word_with_neither_concept_nor_gloss_is_an_error() {
        let report = one_entry(None, Vec::new()).validate();
        assert!(report.errors().any(|i| i.code == "no_gloss"), "{report}");
    }

    #[test]
    fn duplicate_word_ids_are_an_error_and_duplicate_cognate_sets_only_warn() {
        let mut lexicon = build(2, 42);
        let mut clash = lexicon.iter().next().unwrap().clone();
        clash.concept = Some(ConceptKey::new("STAR"));
        lexicon.push(clash);

        let report = lexicon.validate();
        assert!(
            report.errors().any(|i| i.code == "duplicate_word_id"),
            "{report}"
        );
        assert!(
            report.warnings().any(|i| i.code == "duplicate_cognate_set"),
            "doublets are legitimate, so this must be a warning: {report}"
        );
    }

    #[test]
    fn two_unglossed_words_for_one_concept_are_reported_as_synonyms() {
        let mut lexicon = Lexicon::new();
        lexicon.push(entry("w_0001", Some("WIND"), &[]));
        lexicon.push(entry("w_0002", Some("WIND"), &[]));
        let report = lexicon.validate();
        assert!(
            report.warnings().any(|i| i.code == "duplicate_concept"),
            "nothing tells these two apart, so they are synonyms: {report}"
        );
    }

    #[test]
    fn an_elaborated_concept_is_a_set_of_distinctions_not_of_synonyms() {
        // M15's shape: one concept, each word glossed with the sense it names.
        let mut lexicon = Lexicon::new();
        lexicon.push(entry(
            "w_0001",
            Some("WIND"),
            &["the cold wind from the night-side"],
        ));
        lexicon.push(entry(
            "w_0002",
            Some("WIND"),
            &["the hot wind off the day-side"],
        ));
        lexicon.push(entry(
            "w_0003",
            Some("WIND"),
            &["the still place where they meet"],
        ));
        let report = lexicon.validate();
        assert!(
            !report.issues.iter().any(|i| i.code == "duplicate_concept"),
            "three declared senses were reported as synonyms: {report}"
        );
    }

    #[test]
    fn a_repeated_sense_under_one_concept_is_still_synonymy() {
        let mut lexicon = Lexicon::new();
        lexicon.push(entry("w_0001", Some("WIND"), &["a wind"]));
        lexicon.push(entry("w_0002", Some("WIND"), &["a wind"]));
        lexicon.push(entry("w_0003", Some("WIND"), &["a gale"]));
        let report = lexicon.validate();
        assert!(
            report.warnings().any(|i| i.code == "duplicate_concept"),
            "two words glossed identically are not a distinction: {report}"
        );
    }

    #[test]
    fn an_empty_lexicon_notes_rather_than_erroring() {
        let report = Lexicon::new().validate();
        assert!(report.is_ok());
        assert!(report.issues.iter().any(|i| i.code == "empty"));
    }

    #[test]
    fn a_segment_outside_the_inventory_is_an_error() {
        let mut lexicon = one_entry(Some("STAR"), vec![]);
        // `ph_zzz` is in no inventory anywhere.
        lexicon.push(WordEntry {
            id: WordId::new("w_0002"),
            concept: Some(ConceptKey::new("SUN")),
            phonemic_form: Root {
                syllables: vec![Syllable {
                    pattern: "CV".to_owned(),
                    segments: vec![
                        stem_core::PhonemeId::new("ph_zzz"),
                        stem_core::PhonemeId::new("ph_a"),
                    ],
                    stress: None,
                }],
            },
            glosses: Vec::new(),
            part_of_speech: PartOfSpeech::Noun,
            cognate_set: CognateSetId::new("cog_x_0002"),
            source: WordSource::Authored,
            trace: None,
            morphemes: Vec::new(),
            bases: Vec::new(),
            senses: Vec::new(),
            sense_history: None,
        });

        let report = check_against_inventory(&lexicon, &inventory());
        assert!(
            report.errors().any(|i| i.code == "unknown_phoneme"),
            "{report}"
        );
    }

    #[test]
    fn a_syllable_whose_pattern_disagrees_with_its_segments_warns_but_stays_valid() {
        let lexicon = Lexicon::from_entries([WordEntry {
            id: WordId::new("w_0001"),
            concept: Some(ConceptKey::new("STAR")),
            phonemic_form: Root {
                syllables: vec![Syllable {
                    // Says CVC, holds CV — what M3's vowel loss will produce.
                    pattern: "CVC".to_owned(),
                    segments: vec![
                        stem_core::PhonemeId::new("ph_t"),
                        stem_core::PhonemeId::new("ph_a"),
                    ],
                    stress: None,
                }],
            },
            glosses: Vec::new(),
            part_of_speech: PartOfSpeech::Noun,
            cognate_set: CognateSetId::new("cog_x_0001"),
            source: WordSource::Authored,
            trace: None,
            morphemes: Vec::new(),
            bases: Vec::new(),
            senses: Vec::new(),
            sense_history: None,
        }]);
        let report = check_against_inventory(&lexicon, &inventory());
        assert!(
            report.is_ok(),
            "nothing reads pattern, so nothing is broken: {report}"
        );
        assert!(
            report
                .warnings()
                .any(|i| i.code == "syllable_shape_mismatch"),
            "{report}"
        );
    }

    /// Two phonemes may share a romanisation, so `Root` equality is not the same
    /// question as "does the dictionary print this headword twice?".
    #[test]
    fn homophones_are_detected_over_the_written_form_not_over_segment_ids() {
        let inventory = PhonemeInventory::from_phonemes([
            Phoneme::new("ph_k", "k", SegmentKind::Consonant),
            // Distinct phoneme, distinct IPA, same romanisation.
            Phoneme::new("ph_q", "q", SegmentKind::Consonant).with_romanization("k"),
            Phoneme::new("ph_a", "a", SegmentKind::Vowel),
        ]);
        let word = |id: &str, first: &str, set: &str| WordEntry {
            id: WordId::new(id),
            concept: None,
            phonemic_form: Root {
                syllables: vec![Syllable {
                    pattern: "CV".to_owned(),
                    segments: vec![
                        stem_core::PhonemeId::new(first),
                        stem_core::PhonemeId::new("ph_a"),
                    ],
                    stress: None,
                }],
            },
            glosses: vec!["thing".to_owned()],
            part_of_speech: PartOfSpeech::Noun,
            cognate_set: CognateSetId::new(set),
            source: WordSource::Authored,
            trace: None,
            morphemes: Vec::new(),
            bases: Vec::new(),
            senses: Vec::new(),
            sense_history: None,
        };
        let lexicon = Lexicon::from_entries([
            word("w_0001", "ph_k", "cog_x_0001"),
            word("w_0002", "ph_q", "cog_x_0002"),
        ]);

        // The two Roots differ; the rendered forms do not.
        assert_ne!(
            lexicon.iter().next().unwrap().phonemic_form,
            lexicon.iter().nth(1).unwrap().phonemic_form
        );
        let report = check_against_inventory(&lexicon, &inventory);
        assert!(
            report.issues.iter().any(|i| i.code == "homophones"),
            "both print `ka`, so the reader sees a repeat: {report}"
        );
    }

    // --- The validator and the engine must not disagree ---

    /// Direction one: anything `generate-roots` accepts, `new-lexicon` must accept.
    #[test]
    fn a_language_that_can_generate_roots_can_seed_a_lexicon() {
        let inventory = inventory();
        let phonotactics = phonotactics();
        assert!(stem_phonology::RootGenerator::new(&inventory, &phonotactics).is_ok());
        assert!(
            build_proto_lexicon(
                &LanguageId::new("x"),
                &inventory,
                &phonotactics,
                &meanings(&[])[..5],
                1
            )
            .is_ok()
        );
    }

    /// The lexicon twin of M1's `a_feature_fault_does_not_block_generation`.
    #[test]
    fn a_feature_fault_does_not_block_lexicon_seeding() {
        let mut inventory = inventory();
        inventory.push(Phoneme::new("ph_e", "e", SegmentKind::Vowel).with_features(
            stem_phonology::FeatureBundle::EMPTY.with(
                stem_phonology::Feature::Syllabic,
                stem_phonology::Sign::Plus,
            ),
        ));
        assert!(
            inventory
                .validate()
                .errors()
                .any(|i| i.code == "missing_required_feature"),
            "the inventory really is feature-broken"
        );
        assert!(
            build_proto_lexicon(
                &LanguageId::new("x"),
                &inventory,
                &phonotactics(),
                &meanings(&[])[..5],
                1
            )
            .is_ok(),
            "a feature fault must not block a lexicon the generator would produce"
        );
    }

    // --- Round-trip and properties ---

    #[test]
    fn a_lexicon_round_trips_through_ron_unchanged() {
        let original = build(10, 42);
        let text = ron::ser::to_string_pretty(&original, ron::ser::PrettyConfig::default())
            .expect("serialise");
        let back: Lexicon = ron::from_str(&text).expect("deserialise");
        assert_eq!(back, original);
    }

    #[test]
    fn a_misspelled_word_field_fails_to_load_rather_than_defaulting() {
        let text = r#"[(
            id: "w_0001",
            concept: "STAR",
            phonemic_form: (syllables: [(pattern: "CV", segments: ["ph_t", "ph_a"])]),
            part_of_speech: noun,
            cognate_st: "cog_x_0001",
        )]"#;
        assert!(
            ron::from_str::<Lexicon>(text).is_err(),
            "a misspelled field must not silently sever a word from its family"
        );
    }

    /// Property (`DESIGN.md` §16.3) over many streams.
    #[test]
    fn generated_lexicons_always_have_unique_ids_and_inventory_segments() {
        let inventory = inventory();
        let phonotactics = phonotactics();
        for seed in 0..500u64 {
            let lexicon = build_proto_lexicon(
                &LanguageId::new("x"),
                &inventory,
                &phonotactics,
                &meanings(&[])[..20],
                seed,
            )
            .expect("generates");

            let ids: std::collections::BTreeSet<&str> =
                lexicon.iter().map(|e| e.id.as_str()).collect();
            let sets: std::collections::BTreeSet<&str> =
                lexicon.iter().map(|e| e.cognate_set.as_str()).collect();
            assert_eq!(ids.len(), lexicon.len(), "seed {seed}: duplicate word id");
            assert_eq!(
                sets.len(),
                lexicon.len(),
                "seed {seed}: duplicate cognate set"
            );

            for entry in lexicon.iter() {
                assert!(!entry.phonemic_form.is_empty());
                for id in entry.segments() {
                    assert!(inventory.get(id).is_some(), "seed {seed}: {id} escaped");
                }
            }
        }
    }

    /// The lexicon stream must be its own, or an M2 change would silently rewrite
    /// M1 output.
    #[test]
    fn the_lexicon_stream_is_independent_of_the_roots_stream() {
        let mut roots_rng = rng_for(42, RngDomain::Roots);
        let mut lexicon_rng = rng_for(42, RngDomain::Lexicon);
        let inventory = inventory();
        let phonotactics = phonotactics();
        let generator = RootGenerator::new(&inventory, &phonotactics).unwrap();
        assert_ne!(
            generator.next_root(&mut roots_rng),
            generator.next_root(&mut lexicon_rng)
        );
    }
}
