const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const addTask = document.querySelector('#add-task');
const taskTitle = document.querySelector('#task-title');
const taskList = document.querySelector('#task-list');
const tasks = document.querySelector('#tasks');
const empty = document.querySelector('#empty');
const reminder = document.querySelector('#reminder');
const minutes = document.querySelector('#minutes');
const duration = document.querySelector('#duration');
const dismissOnEscape = document.querySelector('#dismiss-on-escape');
const start = document.querySelector('#start');
const preview = document.querySelector('#preview');
const status = document.querySelector('#status');
const error = document.querySelector('#error');
const saveError = document.querySelector('#save-error');

let settings = { tasks: [], selected: null, minutes: 5, duration_ms: 2500, dismiss_on_escape: false };
let running = false;
let busy = false;
let canSave = true;
let pendingWrite = Promise.resolve();

function persist() {
  if (!canSave) return;

  const snapshot = { ...settings, tasks: [...settings.tasks] };
  pendingWrite = pendingWrite.then(async () => {
    try {
      await invoke('save_settings', { settings: snapshot });
      saveError.textContent = '';
    } catch (message) {
      saveError.textContent = String(message);
    }
  });
}

function renderControls() {
  const editingLocked = running || busy;
  const hasSelection = settings.selected !== null;

  taskTitle.disabled = editingLocked;
  addTask.querySelector('button').disabled = editingLocked;
  taskList.disabled = editingLocked;
  minutes.disabled = editingLocked;
  duration.disabled = busy;
  dismissOnEscape.disabled = busy;
  start.disabled = busy || !hasSelection;
  start.formNoValidate = running;
  preview.disabled = busy || !hasSelection;
  start.textContent = running ? 'Stop' : 'Start';

  const unit = settings.minutes === 1 ? 'minute' : 'minutes';
  status.textContent = running ? `Reminding you every ${settings.minutes} ${unit}.` : '';
}

function renderTasks() {
  tasks.replaceChildren();
  empty.hidden = settings.tasks.length > 0;

  settings.tasks.forEach((title, index) => {
    const row = document.createElement('li');
    const label = document.createElement('label');
    const radio = document.createElement('input');
    radio.type = 'radio';
    radio.name = 'current-task';
    radio.checked = settings.selected === index;
    radio.addEventListener('change', () => {
      settings.selected = index;
      error.textContent = '';
      renderControls();
      persist();
    });

    const text = document.createElement('span');
    text.textContent = title;
    label.append(radio, text);

    const remove = document.createElement('button');
    remove.type = 'button';
    remove.className = 'remove-task';
    remove.textContent = '×';
    remove.setAttribute('aria-label', `Remove ${title}`);
    remove.addEventListener('click', () => {
      settings.tasks.splice(index, 1);
      if (settings.selected === index) {
        settings.selected = settings.tasks.length ? Math.min(index, settings.tasks.length - 1) : null;
      } else if (settings.selected !== null && settings.selected > index) {
        settings.selected -= 1;
      }
      renderTasks();
      persist();
      const next = tasks.children[index] ?? tasks.lastElementChild;
      (next?.querySelector('button') ?? taskTitle).focus();
    });

    row.append(label, remove);
    tasks.append(row);
  });

  renderControls();
}

taskTitle.addEventListener('input', () => taskTitle.setCustomValidity(''));
addTask.addEventListener('submit', (event) => {
  event.preventDefault();
  const title = taskTitle.value.trim();
  if (!title) {
    taskTitle.setCustomValidity('Enter a task title.');
    taskTitle.reportValidity();
    return;
  }

  settings.tasks.push(title);
  settings.selected = settings.tasks.length - 1;
  taskTitle.value = '';
  error.textContent = '';
  renderTasks();
  persist();
  taskTitle.focus();
});

function saveMinutes() {
  if (minutes.validity.valid && settings.minutes !== minutes.valueAsNumber) {
    settings.minutes = minutes.valueAsNumber;
    persist();
  }
}

function saveDuration() {
  if (duration.validity.valid) {
    const durationMs = Math.round(duration.valueAsNumber * 1000);
    if (settings.duration_ms !== durationMs) {
      settings.duration_ms = durationMs;
      persist();
      invoke('set_overlay_duration', { durationMs }).catch((message) => {
        error.textContent = String(message);
      });
    }
  }
  return settings.duration_ms;
}

minutes.addEventListener('change', saveMinutes);
duration.addEventListener('change', saveDuration);
dismissOnEscape.addEventListener('change', async () => {
  settings.dismiss_on_escape = dismissOnEscape.checked;
  persist();
  try {
    await invoke('set_dismiss_on_escape', { enabled: dismissOnEscape.checked });
  } catch (message) {
    error.textContent = String(message);
  }
});

reminder.addEventListener('submit', async (event) => {
  event.preventDefault();
  if (busy || settings.selected === null) return;

  const restoreFocus = document.activeElement === start;
  if (!running) {
    saveMinutes();
    saveDuration();
  }
  busy = true;
  error.textContent = '';
  renderControls();
  try {
    if (running) {
      await invoke('stop_reminders');
      running = false;
    } else {
      await invoke('start_reminders', {
        title: settings.tasks[settings.selected],
        minutes: settings.minutes,
        durationMs: settings.duration_ms,
        dismissOnEscape: settings.dismiss_on_escape,
      });
      running = true;
    }
  } catch (message) {
    error.textContent = String(message);
  } finally {
    busy = false;
    renderControls();
    if (restoreFocus && document.activeElement === document.body) start.focus();
  }
});

preview.addEventListener('click', async () => {
  if (!duration.reportValidity()) return;
  error.textContent = '';
  try {
    await invoke('preview_reminder', {
      title: settings.tasks[settings.selected],
      durationMs: saveDuration(),
      dismissOnEscape: settings.dismiss_on_escape,
    });
  } catch (message) {
    error.textContent = String(message);
  }
});

async function load() {
  await listen('reminder-error', ({ payload }) => {
    running = false;
    error.textContent = payload;
    renderControls();
  });
  try {
    settings = await invoke('load_settings');
  } catch (message) {
    canSave = false;
    saveError.textContent = `${message} Changes will stay in this session.`;
  }
  minutes.value = settings.minutes;
  duration.value = settings.duration_ms / 1000;
  dismissOnEscape.checked = settings.dismiss_on_escape;
  renderTasks();
}

load().catch((message) => {
  error.textContent = `Could not initialize Task in View. ${message}`;
});
