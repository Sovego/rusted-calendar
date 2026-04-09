<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Calendar } from "$lib/types";

  let calendars = $state<Calendar[]>([]);
  let adding = $state(false);
  let newName = $state("");

  async function loadCalendars() {
    try {
      calendars = await invoke<Calendar[]>("list_calendars");
    } catch (e) {
      console.error("Failed to load calendars:", e);
    }
  }

  $effect(() => {
    loadCalendars();
  });

  function startAdding() {
    adding = true;
    newName = "";
  }

  function cancelAdding() {
    adding = false;
    newName = "";
  }

  async function createCalendar() {
    const name = newName.trim();
    if (!name) return;
    try {
      await invoke("create_calendar", { input: { name } });
      adding = false;
      newName = "";
      await loadCalendars();
    } catch (e) {
      console.error("Failed to create calendar:", e);
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") createCalendar();
    else if (e.key === "Escape") cancelAdding();
  }
</script>

<div class="calendar-list">
  {#each calendars as cal (cal.id)}
    <div class="calendar-row">
      <span class="color-dot" style="background-color: {cal.color};"></span>
      <span class="cal-name">{cal.name}</span>
    </div>
  {/each}

  {#if adding}
    <div class="add-row">
      <input
        class="add-input"
        type="text"
        placeholder="Calendar name…"
        bind:value={newName}
        onkeydown={handleKeydown}
      />
    </div>
  {:else}
    <button class="add-btn" onclick={startAdding}>+ Add calendar</button>
  {/if}
</div>

<style>
  .calendar-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 0 8px;
  }

  .calendar-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 5px 4px;
    border-radius: var(--radius);
    cursor: default;
  }

  .calendar-row:hover {
    background: var(--bg-tertiary);
  }

  .color-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .cal-name {
    font-size: 13px;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
