<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Calendar, Task } from "$lib/types";

  let tasks = $state<Task[]>([]);
  let calendars = $state<Calendar[]>([]);
  let adding = $state(false);
  let newSummary = $state("");

  function priorityLabel(p: number): { label: string; color: string } {
    if (p >= 1 && p <= 4) return { label: "High", color: "var(--danger)" };
    if (p === 5) return { label: "Med", color: "var(--warning)" };
    return { label: "Low", color: "var(--success)" };
  }

  async function loadTasks() {
    try {
      const cals = await invoke<Calendar[]>("list_calendars");
      calendars = cals;

      const allTasks: Task[] = [];
      await Promise.all(
        cals.map(async (cal) => {
          try {
            const t = await invoke<Task[]>("list_tasks_by_calendar", {
              calendarId: cal.id,
            });
            allTasks.push(...t);
          } catch {
            // Empty calendar — ignore
          }
        })
      );
      tasks = allTasks;
    } catch (e) {
      console.error("Failed to load tasks:", e);
    }
  }

  $effect(() => {
    loadTasks();
  });

  async function toggleTask(task: Task) {
    const newStatus =
      task.status === "completed" ? "needs-action" : "completed";
    try {
      await invoke("update_task", {
        id: task.id,
        input: { status: newStatus },
      });
      await loadTasks();
    } catch (e) {
      console.error("Failed to update task:", e);
    }
  }

  function startAdding() {
    adding = true;
    newSummary = "";
  }

  function cancelAdding() {
    adding = false;
    newSummary = "";
  }

  async function createTask() {
    const summary = newSummary.trim();
    if (!summary || calendars.length === 0) return;
    try {
      await invoke("create_task", {
        input: {
          calendar_id: calendars[0].id,
          summary,
        },
      });
      adding = false;
      newSummary = "";
      await loadTasks();
    } catch (e) {
      console.error("Failed to create task:", e);
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") createTask();
    else if (e.key === "Escape") cancelAdding();
  }

  function formatDue(due: string | null): string {
    if (!due) return "";
    return due.slice(0, 10);
  }
</script>

<div class="task-panel">
  {#each tasks as task (task.id)}
    {@const prio = priorityLabel(task.priority)}
    <div class="task-card" class:completed={task.status === "completed"}>
      <label class="task-check-label">
        <input
          type="checkbox"
          checked={task.status === "completed"}
          onchange={() => toggleTask(task)}
        />
        <span class="task-summary">{task.summary}</span>
      </label>
      <div class="task-meta">
        {#if task.due}
          <span class="task-due">{formatDue(task.due)}</span>
        {/if}
        {#if task.priority > 0}
          <span class="task-prio" style="color: {prio.color};">{prio.label}</span>
        {/if}
      </div>
    </div>
  {/each}

  {#if tasks.length === 0 && !adding}
    <p class="empty-msg">No tasks yet</p>
  {/if}

  {#if adding}
    <div class="add-row">
      <input
        class="add-input"
        type="text"
        placeholder="Task summary…"
        bind:value={newSummary}
        onkeydown={handleKeydown}
      />
    </div>
  {:else}
    <button class="add-btn" onclick={startAdding}>+ Add task</button>
  {/if}
</div>

<style>
  .task-panel {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 0 8px 8px;
  }

  .task-card {
    background: var(--card-bg);
    border-radius: var(--radius);
    padding: 6px 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    border: 1px solid var(--border);
  }

  .task-card.completed {
    opacity: 0.5;
  }

  .task-card.completed .task-summary {
    text-decoration: line-through;
    color: var(--text-muted);
  }

  .task-check-label {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    cursor: pointer;
  }

  .task-check-label input[type="checkbox"] {
    margin-top: 2px;
    cursor: pointer;
    accent-color: var(--accent);
    flex-shrink: 0;
  }

  .task-summary {
    font-size: 13px;
    color: var(--text-primary);
    line-height: 1.4;
    word-break: break-word;
  }

  .task-meta {
    display: flex;
    gap: 8px;
    padding-left: 18px;
  }

  .task-due {
    font-size: 11px;
    color: var(--text-muted);
  }

  .task-prio {
    font-size: 11px;
    font-weight: 600;
  }

  .empty-msg {
    font-size: 12px;
    color: var(--text-muted);
    padding: 4px 0;
    text-align: center;
  }

  .add-btn {
    background: none;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 12px;
    padding: 5px 4px;
    text-align: left;
    border-radius: var(--radius);
    transition: color 0.15s;
  }

  .add-btn:hover {
    color: var(--text-primary);
  }

  .add-row {
    padding: 2px 0;
  }

  .add-input {
    width: 100%;
    background: var(--bg-primary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text-primary);
    font-size: 12px;
    padding: 4px 8px;
    outline: none;
  }

  .add-input:focus {
    border-color: var(--accent);
  }
</style>
