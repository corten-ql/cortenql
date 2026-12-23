//! A resolver for each field with `@resolver`.
use cortenql::prelude::*;

use crate::schema::{mutation, query};
use crate::store::{problem, valid_title, Task, Tasks};

#[resolver]
async fn all_tasks(ctx: FieldContext<query::Tasks>, tasks: &Tasks) -> FieldResult<query::Tasks> {
    tasks.0.lock().unwrap().iter().enumerate().map(|(id, task)| task.to_task(&ctx, id)).collect()
}

/// Computed from another field, which the engine resolves once even if the client selects it too.
#[resolver(query = "tasks { isDone }")]
async fn progress(ctx: FieldContext<query::Progress>) -> FieldResult<query::Progress> {
    let tasks = ctx.query_value().await?.tasks_or_throw()?;
    let mut done = 0;
    for task in &tasks {
        done += usize::from(task.is_done_or_throw()?);
    }
    Ok(format!("{done} of {} done", tasks.len()))
}

#[resolver]
async fn add_task(ctx: FieldContext<mutation::AddTask>, tasks: &Tasks) -> FieldResult<mutation::AddTask> {
    let task = Task { title: valid_title(&ctx.arguments().title()?)?, is_done: false };
    let mut tasks = tasks.0.lock().unwrap();
    tasks.push(task.clone());
    task.to_task(&ctx, tasks.len() - 1).map(Some)
}

#[resolver]
async fn update_task(ctx: FieldContext<mutation::UpdateTask>, tasks: &Tasks) -> FieldResult<mutation::UpdateTask> {
    let arguments = ctx.arguments();
    let title = arguments.title()?.map(|title| valid_title(&title)).transpose()?;
    let id = arguments.id()?.parse::<usize>().map_err(|_| problem("There is no such task."))?;
    let mut tasks = tasks.0.lock().unwrap();
    let task = tasks.get_mut(id).ok_or_else(|| problem("There is no such task."))?;
    if let Some(title) = title {
        task.title = title;
    }
    if let Some(is_done) = arguments.is_done()? {
        task.is_done = is_done;
    }
    task.to_task(&ctx, id).map(Some)
}
