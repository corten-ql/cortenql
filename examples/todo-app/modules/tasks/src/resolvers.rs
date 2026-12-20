//! A resolver for each field with `@resolver`.
use cortenql::prelude::*;
use std::sync::Arc;

use crate::schema::{self, mutation, query};
use crate::store::{problem, valid_title, Task, Tasks};

struct AllTasks {
    tasks: Arc<Tasks>,
}
#[resolver(tasks)]
impl FieldResolver<query::Tasks> for AllTasks {
    async fn resolve(&self, ctx: FieldContext<query::Tasks>) -> Result<Vec<schema::Task>> {
        self.tasks.0.lock().unwrap().iter().enumerate().map(|(id, task)| task.to_graphql(&ctx, id)).collect()
    }
}

/// Computed from another field, which the engine resolves once even if the client selects it too.
struct Progress;
#[resolver]
impl FieldResolver<query::Progress> for Progress {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::query("tasks { isDone }")
    }
    async fn resolve(&self, ctx: FieldContext<query::Progress>) -> Result<String> {
        let tasks = ctx.query_value().await?.tasks_or_throw()?;
        let mut done = 0;
        for task in &tasks {
            done += usize::from(task.is_done_or_throw()?);
        }
        Ok(format!("{done} of {} done", tasks.len()))
    }
}

struct AddTask {
    tasks: Arc<Tasks>,
}
#[resolver(tasks)]
impl FieldResolver<mutation::AddTask> for AddTask {
    async fn resolve(&self, ctx: FieldContext<mutation::AddTask>) -> Result<Option<schema::Task>> {
        let task = Task { title: valid_title(&ctx.arguments().title()?)?, is_done: false };
        let mut tasks = self.tasks.0.lock().unwrap();
        tasks.push(task.clone());
        task.to_graphql(&ctx, tasks.len() - 1).map(Some)
    }
}

struct UpdateTask {
    tasks: Arc<Tasks>,
}
#[resolver(tasks)]
impl FieldResolver<mutation::UpdateTask> for UpdateTask {
    async fn resolve(&self, ctx: FieldContext<mutation::UpdateTask>) -> Result<Option<schema::Task>> {
        let arguments = ctx.arguments();
        let title = arguments.title()?.map(|title| valid_title(&title)).transpose()?;
        let id = arguments.id()?.parse::<usize>().map_err(|_| problem("There is no such task."))?;
        let mut tasks = self.tasks.0.lock().unwrap();
        let task = tasks.get_mut(id).ok_or_else(|| problem("There is no such task."))?;
        if let Some(title) = title {
            task.title = title;
        }
        if let Some(is_done) = arguments.is_done()? {
            task.is_done = is_done;
        }
        task.to_graphql(&ctx, id).map(Some)
    }
}
