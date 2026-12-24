const element = (id) => document.getElementById(id);

// Sends an operation and gives its data. A GraphQL error comes with the status 200, in `errors` of the response.
async function graphql(query, variables = {}) {
  const response = await fetch("/graphql", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ query, variables }),
  });
  if (!response.ok) throw new Error(`The server answered with the status ${response.status}.`);
  const { data, errors } = await response.json();
  if (errors?.length) throw new Error(errors.map((error) => error.message).join("\n"));
  return data;
}

const TASKS = "query Tasks { progress tasks { id title isDone } }";
const ADD_TASK = "mutation AddTask($title: String!) { addTask(title: $title) { id } }";
const UPDATE_TASK = `mutation UpdateTask($id: ID!, $title: String, $isDone: Boolean) {
  updateTask(id: $id, title: $title, isDone: $isDone) { id }
}`;

function showError(message) {
  element("error").textContent = message;
  element("error").hidden = !message;
}

// The text of each title field that the server has or is getting. A field with another text is being edited.
const saved = new WeakMap();

// Changes the items that are there instead of making new ones, so that the keyboard focus stays where it is.
async function load() {
  const { progress, tasks } = await graphql(TASKS);
  element("progress").textContent = progress;
  const list = element("tasks");
  tasks.forEach(({ id, title, isDone }, index) => {
    const [done, name] = (list.children[index] ?? list.appendChild(taskItem(id))).children;
    done.checked = isDone;
    done.setAttribute("aria-label", `${title} is done`);
    // Not while somebody is typing in it: the text is only theirs until they press Enter or leave the field.
    if (name.value === saved.get(name)) {
      name.value = title;
      saved.set(name, title);
    }
  });
  // The server has started again with fewer tasks.
  while (list.children.length > tasks.length) list.lastElementChild.remove();
}

// Runs a mutation and shows the tasks as the server has them now, also if it refused the change.
async function change(query, variables) {
  let problem = "";
  try {
    await graphql(query, variables);
  } catch (error) {
    problem = error.message;
  }
  try {
    await load();
  } catch (error) {
    problem ||= error.message;
  }
  showError(problem);
  return !problem;
}

function taskItem(id) {
  const done = document.createElement("input");
  done.type = "checkbox";
  done.addEventListener("change", () => change(UPDATE_TASK, { id, isDone: done.checked }));

  // The event comes when the person presses Enter or leaves the field.
  const name = document.createElement("input");
  name.setAttribute("aria-label", "Title");
  saved.set(name, name.value);
  name.addEventListener("change", () => {
    saved.set(name, name.value);
    change(UPDATE_TASK, { id, title: name.value });
  });

  const item = document.createElement("li");
  item.append(done, name);
  return item;
}

element("add").addEventListener("submit", async (event) => {
  event.preventDefault();
  const field = element("title");
  const title = field.value;
  // A form whose button is disabled cannot be sent, so a second Enter does not add the task twice.
  event.submitter.disabled = true;
  // The server decides what a valid title is. The field can have the start of the next one by the time it answers.
  if ((await change(ADD_TASK, { title })) && field.value === title) field.value = "";
  event.submitter.disabled = false;
});

load().catch((error) => showError(error.message));
