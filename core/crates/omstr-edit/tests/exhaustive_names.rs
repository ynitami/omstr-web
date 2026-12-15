use omstr_edit::custom_editing::CustomEditError;
use omstr_edit::control_code::CodeRefusal;
use omstr_edit::document_state::rule_set::RuleSetNotice;
use omstr_edit::event_editing::EditError;
use omstr_edit::finding_destinations::FindingTarget;
use omstr_edit::finding_stages::FindingStageKey;
use omstr_edit::finding_summary::FindingObject;
use omstr_edit::fork_editing::{BranchOwner, ElementContainer, ElementLocation, ForkEditError};
use omstr_edit::fork_tree::ForkTreeCommand;
use omstr_edit::mask_notices::MaskNoticeKind;
use omstr_edit::paper_notices::PaperNoticeKind;
use omstr_edit::sheet_notices::SheetNoticeKind;
use omstr_edit::split_editing::SplitRefusal;
use omstr_edit::split_notices::SplitNoticeKind;
use omstr_model::competition_class::CompetitionClassID;
use omstr_model::course_mask::MaskEditID;
use omstr_model::event::{ControlID, CourseControlID, CourseID, RuleSetReference};
use omstr_model::forking::{BranchID, ForkID, ForkingError, ForkingProblem, LoopID};
use omstr_model::sheet::SheetID;
use omstr_rules::FeatureOrigin;

fn names_match(found: Vec<&str>, swift: &[&str], web_only: &[&str]) {
    let mut from_swift: Vec<&str> = found.iter().copied().filter(|name| !name.starts_with("web:")).collect();
    let mut expected: Vec<&str> = swift.to_vec();
    from_swift.sort();
    expected.sort();
    assert_eq!(from_swift, expected);
    let mut added: Vec<&str> = found.iter().copied().filter_map(|name| name.strip_prefix("web:")).collect();
    let mut declared: Vec<&str> = web_only.to_vec();
    added.sort();
    declared.sort();
    assert_eq!(added, declared);
}

fn fork() -> ForkID {
    ForkID::new("f")
}

#[test]
fn fork_edit_error_names_every_case_of_swifts_list_and_the_one_added_for_nesting() {
    let name = |error: &ForkEditError| match error {
        ForkEditError::NoSuchContainer => "noSuchContainer",
        ForkEditError::NoSuchElement => "noSuchElement",
        ForkEditError::NoSuchFork => "noSuchFork",
        ForkEditError::NoSuchLoop => "noSuchLoop",
        ForkEditError::NoSuchBranch => "noSuchBranch",
        ForkEditError::NotAControl => "notAControl",
        ForkEditError::LastBranch => "lastBranch",
        ForkEditError::WouldContainItself(_) => "wouldContainItself",
        ForkEditError::NestedTooDeep => "web:nestedTooDeep",
    };
    let values = [
        ForkEditError::NoSuchContainer,
        ForkEditError::NoSuchElement,
        ForkEditError::NoSuchFork,
        ForkEditError::NoSuchLoop,
        ForkEditError::NoSuchBranch,
        ForkEditError::NotAControl,
        ForkEditError::LastBranch,
        ForkEditError::WouldContainItself(fork()),
        ForkEditError::NestedTooDeep,
    ];
    names_match(
        values.iter().map(name).collect(),
        &["noSuchContainer", "noSuchElement", "noSuchFork", "noSuchLoop", "noSuchBranch", "notAControl", "lastBranch", "wouldContainItself"],
        &["nestedTooDeep"],
    );
}

#[test]
fn edit_error_names_every_case_of_swifts_list_and_the_ones_that_wrap_other_errors() {
    let name = |error: &EditError| match error {
        EditError::NoSuchCourse => "noSuchCourse",
        EditError::NoSuchControl => "noSuchControl",
        EditError::NoSuchUnderlay => "noSuchUnderlay",
        EditError::NoSuchBend => "noSuchBend",
        EditError::UnsupportedPrintScale(_) => "unsupportedPrintScale",
        EditError::NotEnoughCorrespondences => "notEnoughCorrespondences",
        EditError::NoSuchCourseControl => "noSuchCourseControl",
        EditError::NoSuchClass => "noSuchClass",
        EditError::EmptyClassName => "emptyClassName",
        EditError::DuplicateClassName(_) => "duplicateClassName",
        EditError::NoSuchTeam => "noSuchTeam",
        EditError::NoSuchCompetitor => "noSuchCompetitor",
        EditError::InvalidCellSize(_) => "invalidCellSize",
        EditError::RefusedCode(_) => "refusedCode",
        EditError::SymbolSizePercentOutOfRange(_) => "symbolSizePercentOutOfRange",
        EditError::Fork(_) => "web:fork",
        EditError::Split(_) => "web:split",
        EditError::Forking(_) => "web:forking",
        EditError::Custom(_) => "web:custom",
        EditError::Assignment(_) => "web:assignment",
    };
    let values = [
        EditError::NoSuchCourse,
        EditError::NoSuchControl,
        EditError::NoSuchUnderlay,
        EditError::NoSuchBend,
        EditError::UnsupportedPrintScale(1),
        EditError::NotEnoughCorrespondences,
        EditError::NoSuchCourseControl,
        EditError::NoSuchClass,
        EditError::EmptyClassName,
        EditError::DuplicateClassName(String::new()),
        EditError::NoSuchTeam,
        EditError::NoSuchCompetitor,
        EditError::InvalidCellSize(0.0),
        EditError::RefusedCode(CodeRefusal::Empty),
        EditError::SymbolSizePercentOutOfRange(0),
        EditError::Fork(ForkEditError::NoSuchFork),
        EditError::Split(SplitRefusal::FirstElement),
        EditError::Forking(ForkingError::UnknownFork(fork())),
        EditError::Custom(CustomEditError::NoSuchColor),
        EditError::Assignment(Vec::new()),
    ];
    names_match(
        values.iter().map(name).collect(),
        &[
            "noSuchCourse",
            "noSuchControl",
            "noSuchUnderlay",
            "noSuchBend",
            "unsupportedPrintScale",
            "notEnoughCorrespondences",
            "noSuchClass",
            "emptyClassName",
            "duplicateClassName",
            "noSuchCourseControl",
            "invalidCellSize",
            "noSuchTeam",
            "noSuchCompetitor",
            "refusedCode",
            "symbolSizePercentOutOfRange",
        ],
        &["fork", "split", "forking", "custom", "assignment"],
    );
}

#[test]
fn fork_tree_command_and_finding_object_name_every_case_of_swifts_list() {
    let command = |command: &ForkTreeCommand| match command {
        ForkTreeCommand::AddBranch(_) => "addBranch",
        ForkTreeCommand::RemoveElement(_) => "removeElement",
        ForkTreeCommand::UnmakeLoop(_) => "unmakeLoop",
        ForkTreeCommand::MoveBranch(..) => "moveBranch",
        ForkTreeCommand::RemoveBranch(_) => "removeBranch",
    };
    let commands = [
        ForkTreeCommand::AddBranch(BranchOwner::Fork(fork())),
        ForkTreeCommand::RemoveElement(ElementLocation::new(ElementContainer::Course(CourseID::new("a")), 0)),
        ForkTreeCommand::UnmakeLoop(LoopID::new("l")),
        ForkTreeCommand::MoveBranch(BranchID::new("b"), 1),
        ForkTreeCommand::RemoveBranch(BranchID::new("b")),
    ];
    names_match(commands.iter().map(command).collect(), &["addBranch", "removeElement", "unmakeLoop", "moveBranch", "removeBranch"], &[]);

    let object = |object: &FindingObject| match object {
        FindingObject::Control(_) => "control",
        FindingObject::Leg { .. } => "leg",
        FindingObject::RelayClass(_) => "relayClass",
        FindingObject::Fork(_) => "fork",
        FindingObject::Unresolved(..) => "unresolved",
    };
    let objects = [
        FindingObject::Control(ControlID::new("c")),
        FindingObject::Leg { from: ControlID::new("a"), to: ControlID::new("b"), feature: FeatureOrigin::Underlay { isom: 2017, symbol: "x".to_string() } },
        FindingObject::RelayClass(CompetitionClassID::new("r")),
        FindingObject::Fork(fork()),
        FindingObject::Unresolved(CourseID::new("a"), CourseControlID::new("p")),
    ];
    names_match(objects.iter().map(object).collect(), &["control", "leg", "relayClass", "fork", "unresolved"], &[]);
}

#[test]
fn destination_targets_and_stage_keys_name_every_case_of_swifts_list() {
    let target = |target: &FindingTarget| match target {
        FindingTarget::Control(_) => "control",
        FindingTarget::Leg { .. } => "leg",
        FindingTarget::Fork(_) => "fork",
        FindingTarget::RelayClass(_) => "relayClass",
        FindingTarget::MaskEdit(_) => "maskEdit",
        FindingTarget::SheetWindow(..) => "sheetWindow",
        FindingTarget::SplitRanges(_) => "splitRanges",
        FindingTarget::PrintArea(_) => "printArea",
    };
    let placed = CourseControlID::new("p");
    let targets = [
        FindingTarget::Control(placed.clone()),
        FindingTarget::Leg { from: placed.clone(), to: placed },
        FindingTarget::Fork(fork()),
        FindingTarget::RelayClass(CompetitionClassID::new("r")),
        FindingTarget::MaskEdit(MaskEditID::new("m")),
        FindingTarget::SheetWindow(SheetID::new("s"), None),
        FindingTarget::SplitRanges(CourseID::new("a")),
        FindingTarget::PrintArea(CourseID::new("a")),
    ];
    names_match(targets.iter().map(target).collect(), &["control", "leg", "fork", "relayClass", "maskEdit", "sheetWindow", "splitRanges", "printArea"], &[]);

    let key = |key: &FindingStageKey| match key {
        FindingStageKey::Rule(_) => "rule",
        FindingStageKey::MaskNotice(_) => "maskNotice",
        FindingStageKey::SheetNotice(_) => "sheetNotice",
        FindingStageKey::SplitNotice(_) => "splitNotice",
        FindingStageKey::PaperNotice(_) => "paperNotice",
    };
    let keys = [
        FindingStageKey::Rule(String::new()),
        FindingStageKey::MaskNotice(MaskNoticeKind::WhitensSectionRoute),
        FindingStageKey::SheetNotice(SheetNoticeKind::Overlap),
        FindingStageKey::SplitNotice(SplitNoticeKind::NotOnAnySheet),
        FindingStageKey::PaperNotice(PaperNoticeKind::CourseDoesNotFitA3),
    ];
    names_match(keys.iter().map(key).collect(), &["rule", "maskNotice", "sheetNotice", "splitNotice", "paperNotice"], &[]);
}

#[test]
fn notice_kinds_rule_set_notices_and_forking_problems_name_every_case_of_swifts_list() {
    let mask = |kind: &MaskNoticeKind| match kind {
        MaskNoticeKind::WhitensSectionControl => "whitensSectionControl",
        MaskNoticeKind::WhitensSectionRoute => "whitensSectionRoute",
        MaskNoticeKind::WhitensKeptClearArea => "whitensKeptClearArea",
    };
    names_match(MaskNoticeKind::ALL.iter().map(mask).collect(), &["whitensSectionControl", "whitensSectionRoute", "whitensKeptClearArea"], &[]);

    let sheet = |kind: &SheetNoticeKind| match kind {
        SheetNoticeKind::OutsideMap => "outsideMap",
        SheetNoticeKind::PaperEdge => "paperEdge",
        SheetNoticeKind::Overlap => "overlap",
        SheetNoticeKind::SymbolsDoNotFit => "symbolsDoNotFit",
        SheetNoticeKind::Forked => "forked",
        SheetNoticeKind::NorthLines => "northLines",
    };
    names_match(SheetNoticeKind::ALL.iter().map(sheet).collect(), &["outsideMap", "paperEdge", "overlap", "symbolsDoNotFit", "forked", "northLines"], &[]);

    let split = |kind: &SplitNoticeKind| match kind {
        SplitNoticeKind::NotOnAnySheet => "notOnAnySheet",
    };
    names_match(SplitNoticeKind::ALL.iter().map(split).collect(), &["notOnAnySheet"], &[]);

    let paper = |kind: &PaperNoticeKind| match kind {
        PaperNoticeKind::CourseDoesNotFitA3 => "courseDoesNotFitA3",
        PaperNoticeKind::PrintAreaDoesNotFitA3 => "printAreaDoesNotFitA3",
    };
    names_match(PaperNoticeKind::ALL.iter().map(paper).collect(), &["courseDoesNotFitA3", "printAreaDoesNotFitA3"], &[]);

    let reference = RuleSetReference { id: "x".to_string(), version: 1 };
    let rule_set = |notice: &RuleSetNotice| match notice {
        RuleSetNotice::Missing(_) => "missing",
        RuleSetNotice::Newer(_) => "newer",
    };
    names_match([RuleSetNotice::Missing(reference.clone()), RuleSetNotice::Newer(reference)].iter().map(rule_set).collect(), &["missing", "newer"], &[]);

    let problem = |problem: &ForkingProblem| match problem {
        ForkingProblem::InvalidForks(_) => "invalidForks",
        ForkingProblem::UnknownFork { .. } => "unknownFork",
        ForkingProblem::TooDeep { .. } => "tooDeep",
        ForkingProblem::ForkWithoutBranches(_) => "forkWithoutBranches",
        ForkingProblem::LoopWithoutBranches(_) => "loopWithoutBranches",
        ForkingProblem::EmptyLoopBranch(_) => "emptyLoopBranch",
    };
    let problems = [
        ForkingProblem::InvalidForks(ForkingError::UnknownFork(fork())),
        ForkingProblem::UnknownFork { course: CourseID::new("a"), fork: fork() },
        ForkingProblem::TooDeep { course: CourseID::new("a"), depth: 1, limit: 1 },
        ForkingProblem::ForkWithoutBranches(fork()),
        ForkingProblem::LoopWithoutBranches(LoopID::new("l")),
        ForkingProblem::EmptyLoopBranch(LoopID::new("l")),
    ];
    names_match(problems.iter().map(problem).collect(), &["invalidForks", "unknownFork", "tooDeep", "forkWithoutBranches", "loopWithoutBranches", "emptyLoopBranch"], &[]);
}
