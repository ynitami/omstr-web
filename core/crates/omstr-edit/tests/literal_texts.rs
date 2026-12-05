use omstr_edit::finish_conversion::FinishRefusal;
use omstr_edit::fork_editing::ForkEditError;
use omstr_edit::split_editing::SplitRefusal;
use omstr_model::forking::ForkID;

#[test]
fn split_refusals_read_as_in_c066669() {
    let reasons: Vec<&str> = SplitRefusal::ALL.iter().map(|refusal| refusal.reason()).collect();
    assert_eq!(
        reasons,
        [
            "分岐のあるコースは分けられません",
            "分割範囲のあるコースには分岐を入れられません",
            "前にスタートかコントロールを足すと、ここで分けられます",
            "後ろにコントロールかゴールを足すと、ここで分けられます",
            "ここはもう分け目です",
            "ここは分け目ではありません",
            "最初と最後の要素には分け目を移せません",
            "隣はもう分け目です",
            "このコースにそのコントロールがありません",
        ]
    );
}

#[test]
fn fork_edit_errors_read_as_in_c066669() {
    let errors = [
        (ForkEditError::NoSuchContainer, "置き場所のコースか枝が見つかりません"),
        (ForkEditError::NoSuchElement, "その位置に要素がありません"),
        (ForkEditError::NoSuchFork, "分岐が見つかりません"),
        (ForkEditError::NoSuchBranch, "枝が見つかりません"),
        (ForkEditError::NotAControl, "周回の中心にできるのはコントロールだけです"),
        (ForkEditError::WouldContainItself(ForkID::new("f")), "分岐が自分自身を含むことになるので、この操作はできません"),
    ];
    for (error, expected) in errors {
        assert_eq!(error.message(), expected);
    }
}

#[test]
fn finish_refusals_read_as_in_c066669() {
    assert_eq!(FinishRefusal::NotLast.reason(), "コースの最後のコントロールだけをゴールにできます");
    assert_eq!(FinishRefusal::CourseHasFinish.reason(), "このコースにはもうゴールがあります");
    assert_eq!(FinishRefusal::UsedByOtherCourses(2).reason(), "ほかに 2 コースで使っているので、種類を替えられません");
}
