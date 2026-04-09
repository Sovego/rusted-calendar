<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Calendar, CalendarEvent } from "$lib/types";

  const DAY_HEADERS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
  const MONTH_NAMES = [
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
  ];

  let currentDate = $state(new Date());
  let calendars = $state<Calendar[]>([]);
  let events = $state<CalendarEvent[]>([]);

  let year = $derived(currentDate.getFullYear());
  let month = $derived(currentDate.getMonth());

  let gridDays = $derived.by(() => {
    const firstDay = new Date(year, month, 1);
    const startOffset = (firstDay.getDay() + 6) % 7; // Monday-start
    const today = new Date();
    const todayStr = toDateKey(today);

    const days: { date: Date; isCurrentMonth: boolean; isToday: boolean; key: string }[] = [];

    // Days from previous month
    for (let i = startOffset - 1; i >= 0; i--) {
      const d = new Date(year, month, -i);
      days.push({ date: d, isCurrentMonth: false, isToday: false, key: toDateKey(d) });
    }

    // Days in current month
    const daysInMonth = new Date(year, month + 1, 0).getDate();
    for (let d = 1; d <= daysInMonth; d++) {
      const date = new Date(year, month, d);
      const key = toDateKey(date);
      days.push({ date, isCurrentMonth: true, isToday: key === todayStr, key });
    }

    // Days from next month to complete 42-cell grid
    let next = 1;
    while (days.length < 42) {
      const d = new Date(year, month + 1, next++);
      days.push({ date: d, isCurrentMonth: false, isToday: false, key: toDateKey(d) });
    }

    return days;
  });

  let eventsByDate = $derived.by(() => {
    const map = new Map<string, CalendarEvent[]>();
    for (const ev of events) {
      const key = ev.dtstart.slice(0, 10);
      if (!map.has(key)) map.set(key, []);
      map.get(key)!.push(ev);
    }
    return map;
  });

  let calendarColors = $derived.by(() => {
    const map = new Map<string, string>();
    for (const cal of calendars) {
      map.set(cal.id, cal.color);
    }
    return map;
  });

  function toDateKey(d: Date): string {
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, "0");
    const day = String(d.getDate()).padStart(2, "0");
    return `${y}-${m}-${day}`;
  }

  function monthRangeStart(y: number, m: number): string {
    return `${y}-${String(m + 1).padStart(2, "0")}-01T00:00:00`;
  }

  function monthRangeEnd(y: number, m: number): string {
    const lastDay = new Date(y, m + 1, 0).getDate();
    return `${y}-${String(m + 1).padStart(2, "0")}-${String(lastDay).padStart(2, "0")}T23:59:59`;
  }

  async function loadData() {
    try {
      const cals = await invoke<Calendar[]>("list_calendars");
      calendars = cals;

      const start = monthRangeStart(year, month);
      const end = monthRangeEnd(year, month);

      const allEvents: CalendarEvent[] = [];
      await Promise.all(
        cals.map(async (cal) => {
          try {
            const evs = await invoke<CalendarEvent[]>("list_events", {
              calendarId: cal.id,
              start,
              end,
            });
            allEvents.push(...evs);
          } catch {
            // Calendar may be empty — ignore
          }
        })
      );
      events = allEvents;
    } catch (e) {
      console.error("Failed to load calendar data:", e);
    }
  }

  $effect(() => {
    // Re-run when year or month changes
    const _y = year;
    const _m = month;
    loadData();
  });

  function prevMonth() {
    currentDate = new Date(year, month - 1, 1);
  }

  function nextMonth() {
    currentDate = new Date(year, month + 1, 1);
  }

  function goToday() {
    currentDate = new Date();
  }
</script>

<div class="month-grid">
  <div class="month-toolbar">
    <button class="nav-btn" onclick={prevMonth}>‹</button>
    <h2 class="month-title">{MONTH_NAMES[month]} {year}</h2>
    <button class="nav-btn" onclick={nextMonth}>›</button>
    <button class="today-btn" onclick={goToday}>Today</button>
  </div>

  <div class="day-headers">
    {#each DAY_HEADERS as h}
      <div class="day-header">{h}</div>
    {/each}
  </div>

  <div class="day-cells">
    {#each gridDays as cell (cell.key)}
      <div
        class="day-cell"
        class:other-month={!cell.isCurrentMonth}
        class:today={cell.isToday}
      >
        <span class="day-number">{cell.date.getDate()}</span>

        <div class="cell-events">
          {#each eventsByDate.get(cell.key) ?? [] as ev}
            <div
              class="event-chip"
              style="background-color: {calendarColors.get(ev.calendar_id) ?? '#555'};"
              title={ev.summary}
            >
              {ev.summary}
            </div>
          {/each}
        </div>
      </div>
    {/each}
  </div>
</div>

<style>
  .month-grid {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 0;
  }

  .month-toolbar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .month-title {
    font-size: 18px;
    font-weight: 600;
    color: var(--text-primary);
    min-width: 180px;
    text-align: center;
  }

  .nav-btn {
    background: none;
    border: 1px solid var(--border);
    color: var(--text-secondary);
    cursor: pointer;
    padding: 4px 10px;
    border-radius: var(--radius);
    font-size: 16px;
    line-height: 1;
    transition: background 0.15s;
  }

  .nav-btn:hover {
    background: var(--bg-secondary);
    color: var(--text-primary);
  }

  .today-btn {
    background: var(--accent);
    border: none;
    color: #fff;
    cursor: pointer;
    padding: 5px 12px;
    border-radius: var(--radius);
    font-size: 13px;
    margin-left: 4px;
    transition: opacity 0.15s;
  }

  .today-btn:hover {
    opacity: 0.85;
  }

  .day-headers {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .day-header {
    text-align: center;
    font-size: 11px;
    font-weight: 700;
    color: var(--text-muted);
    padding: 6px 0;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .day-cells {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    grid-template-rows: repeat(6, 1fr);
    flex: 1;
    min-height: 0;
  }

  .day-cell {
    border-right: 1px solid var(--border);
    border-bottom: 1px solid var(--border);
    padding: 4px 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow: hidden;
    cursor: default;
    min-height: 0;
  }

  .day-cell:nth-child(7n) {
    border-right: none;
  }

  .day-cell.other-month {
    opacity: 0.35;
  }

  .day-cell.today .day-number {
    background: var(--accent);
    color: #fff;
    border-radius: 50%;
    width: 22px;
    height: 22px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-weight: 700;
  }

  .day-number {
    font-size: 13px;
    font-weight: 500;
    color: var(--text-primary);
    line-height: 22px;
    padding: 0 2px;
    align-self: flex-start;
  }

  .cell-events {
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow: hidden;
  }

  .event-chip {
    font-size: 11px;
    color: #fff;
    border-radius: 3px;
    padding: 1px 5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    line-height: 1.5;
    cursor: default;
  }
</style>
