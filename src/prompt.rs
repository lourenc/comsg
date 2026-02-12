const MAX_DIFF_LEN: usize = 12_000;

pub fn build(diff: &str, n: u8) -> (String, String) {
    let quantity = if n == 1 {
        "Generate exactly one commit message.".to_string()
    } else {
        format!("Generate exactly {n} distinct suggestions, numbered 1., 2., etc.")
    };

    let system = format!(
        "You are a commit message generator. \
         Output commit messages using the Conventional Commits format: type(scope): description. \
         Common types: feat, fix, docs, style, refactor, perf, test, build, ci, chore. \
         The scope is optional. The description must be lowercase and imperative mood. \
         {quantity} \
         Output ONLY the commit message(s), no extra commentary."
    );

    let truncated = if diff.len() > MAX_DIFF_LEN {
        format!("{}\n[diff truncated]", &diff[..MAX_DIFF_LEN])
    } else {
        diff.to_string()
    };

    let user = format!("Generate a commit message for this diff:\n\n{truncated}");

    (system, user)
}
