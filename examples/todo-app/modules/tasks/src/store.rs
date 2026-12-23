//! The tasks in memory, and which titles they can have.
use cortenql::prelude::*;
use cortenql::{ErroneousFieldException, FieldError};
use std::sync::Mutex;

use crate::schema;

#[derive(Clone)]
pub struct Task {
    pub title: String,
    pub is_done: bool,
}
impl Task {
    pub fn to_graphql(&self, ctx: &Context, id: usize) -> Result<schema::Task> {
        schema::Task::builder(ctx).id(id.to_string()).title(self.title.clone()).is_done(self.is_done).build()
    }
}

/// Stands for a database. The ID of a task is its position.
#[provide]
pub struct Tasks(pub Mutex<Vec<Task>>);
impl Default for Tasks {
    fn default() -> Self {
        let task = |title: &str, is_done| Task { title: title.into(), is_done };
        Self(Mutex::new(vec![
            task("Start the server", true),
            task("Add a task", false),
            task("Open GraphiQL and query the tasks", false),
        ]))
    }
}

/// An error for the person at the page. Its message reaches the client as it is.
pub fn problem(message: &str) -> Throwable {
    ErroneousFieldException::new(vec![FieldError::new(message)]).into()
}
/// A title without the space around it. Fails if nothing is left.
pub fn valid_title(title: &str) -> Result<String> {
    match title.trim() {
        "" => Err(problem("A task needs a title.")),
        title => Ok(title.to_owned()),
    }
}
