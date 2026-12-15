use uuid::Uuid;

use super::project::ProjectId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReviewCommentId(pub Uuid);

/// A removed line exists only before the change, and an added one only after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffSide {
    Old,
    New,
}

/// What the user said about lines of a file that the agents changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewComment {
    id: ReviewCommentId,
    project_id: ProjectId,
    /// Relative to the project's repository.
    path: String,
    side: DiffSide,
    first_line: u32,
    last_line: u32,
    /// The text of those lines when the comment was written.
    quoted: String,
    body: String,
    is_resolved: bool,
}

pub struct NewReviewComment {
    pub project_id: ProjectId,
    pub path: String,
    pub side: DiffSide,
    pub first_line: u32,
    pub last_line: u32,
    pub quoted: String,
    pub body: String,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReviewCommentError {
    #[error("the comment cannot be blank")]
    BlankBody,
    #[error("the comment needs a file")]
    BlankPath,
    #[error("lines are counted from 1, and the last cannot come before the first")]
    InvalidLines,
}

impl ReviewComment {
    pub fn write(new: NewReviewComment) -> Result<Self, ReviewCommentError> {
        let path = new.path.trim();
        if path.is_empty() {
            return Err(ReviewCommentError::BlankPath);
        }
        if new.first_line == 0 || new.last_line < new.first_line {
            return Err(ReviewCommentError::InvalidLines);
        }
        Ok(Self {
            id: ReviewCommentId(Uuid::new_v4()),
            project_id: new.project_id,
            path: path.to_owned(),
            side: new.side,
            first_line: new.first_line,
            last_line: new.last_line,
            quoted: new.quoted,
            body: non_blank(&new.body)?,
            is_resolved: false,
        })
    }

    /// Rebuilds a comment that was saved. The values were checked when it was written.
    pub fn restore(parts: RestoredReviewComment) -> Self {
        Self {
            id: parts.id,
            project_id: parts.project_id,
            path: parts.path,
            side: parts.side,
            first_line: parts.first_line,
            last_line: parts.last_line,
            quoted: parts.quoted,
            body: parts.body,
            is_resolved: parts.is_resolved,
        }
    }

    pub fn reword(&mut self, body: &str) -> Result<(), ReviewCommentError> {
        self.body = non_blank(body)?;
        Ok(())
    }

    pub fn set_resolved(&mut self, is_resolved: bool) {
        self.is_resolved = is_resolved;
    }

    pub fn id(&self) -> ReviewCommentId {
        self.id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn side(&self) -> DiffSide {
        self.side
    }

    pub fn first_line(&self) -> u32 {
        self.first_line
    }

    pub fn last_line(&self) -> u32 {
        self.last_line
    }

    pub fn quoted(&self) -> &str {
        &self.quoted
    }

    pub fn body(&self) -> &str {
        &self.body
    }

    pub fn is_resolved(&self) -> bool {
        self.is_resolved
    }
}

pub struct RestoredReviewComment {
    pub id: ReviewCommentId,
    pub project_id: ProjectId,
    pub path: String,
    pub side: DiffSide,
    pub first_line: u32,
    pub last_line: u32,
    pub quoted: String,
    pub body: String,
    pub is_resolved: bool,
}

fn non_blank(body: &str) -> Result<String, ReviewCommentError> {
    let body = body.trim();
    match body.is_empty() {
        true => Err(ReviewCommentError::BlankBody),
        false => Ok(body.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comment(path: &str, first_line: u32, last_line: u32, body: &str) -> NewReviewComment {
        NewReviewComment {
            project_id: ProjectId(Uuid::new_v4()),
            path: path.into(),
            side: DiffSide::New,
            first_line,
            last_line,
            quoted: "let x = 1;".into(),
            body: body.into(),
        }
    }

    #[test]
    fn a_comment_needs_words_a_file_and_real_lines() {
        let written = ReviewComment::write(comment(" src/a.rs ", 3, 5, " Por quê? ")).unwrap();
        assert_eq!((written.path(), written.body()), ("src/a.rs", "Por quê?"));
        assert!(!written.is_resolved());

        let blank = ReviewComment::write(comment("src/a.rs", 3, 3, "  "));
        assert_eq!(blank.unwrap_err(), ReviewCommentError::BlankBody);
        let no_file = ReviewComment::write(comment("", 3, 3, "x"));
        assert_eq!(no_file.unwrap_err(), ReviewCommentError::BlankPath);
        for (first, last) in [(0, 1), (5, 4)] {
            let lines = ReviewComment::write(comment("a", first, last, "x"));
            assert_eq!(lines.unwrap_err(), ReviewCommentError::InvalidLines);
        }
    }

    #[test]
    fn a_comment_can_be_reworded_and_resolved() {
        let mut written = ReviewComment::write(comment("a", 1, 1, "x")).unwrap();
        written.reword(" Troque por const ").unwrap();
        written.set_resolved(true);
        assert_eq!(written.body(), "Troque por const");
        assert!(written.is_resolved());
        assert_eq!(
            written.reword("").unwrap_err(),
            ReviewCommentError::BlankBody
        );
        assert_eq!(written.body(), "Troque por const");
    }
}
