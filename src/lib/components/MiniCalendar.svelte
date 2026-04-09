<script lang="ts">
  const DAY_HEADERS = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
  const MONTH_NAMES = [
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
  ];

  let currentDate = $state(new Date());

  let year = $derived(currentDate.getFullYear());
  let month = $derived(currentDate.getMonth());

  let gridDays = $derived.by(() => {
    const firstDay = new Date(year, month, 1);
    // Monday-start: getDay() returns 0=Sun..6=Sat, convert to 0=Mon..6=Sun
    const startOffset = (firstDay.getDay() + 6) % 7;
    const today = new Date();
    const todayStr = `${today.getFullYear()}-${today.getMonth()}-${today.getDate()}`;

    const days: { date: number; isCurrentMonth: boolean; isToday: boolean; key: string }[] = [];

    // Fill cells before month start
    for (let i = startOffset - 1; i >= 0; i--) {
      const d = new Date(year, month, -i);
      days.push({
        date: d.getDate(),
        isCurrentMonth: false,
        isToday: false,
        key: `prev-${i}`,
      });
    }

    // Fill current month days
    const daysInMonth = new Date(year, month + 1, 0).getDate();
    for (let d = 1; d <= daysInMonth; d++) {
      const key = `${year}-${month}-${d}`;
      days.push({
        date: d,
        isCurrentMonth: true,
        isToday: key === todayStr,
        key,
      });
    }

    // Fill remaining cells to complete the grid (max 42 cells)
    let next = 1;
    while (days.length < 42) {
      days.push({
        date: next++,
        isCurrentMonth: false,
        isToday: false,
        key: `next-${next}`,
      });
    }

    return days;
  });

  function prevMonth() {
    currentDate = new Date(year, month - 1, 1);
  }

  function nextMonth() {
    currentDate = new Date(year, month + 1, 1);
  }
</script>

<div class="mini-calendar">
  <div class="mini-nav">
    <button class="nav-btn" onclick={prevMonth}>‹</button>
    <span class="mini-month-label">{MONTH_NAMES[month]} {year}</span>
    <button class="nav-btn" onclick={nextMonth}>›</button>
  </div>

  <div class="mini-grid">
    {#each DAY_HEADERS as h}
      <div class="mini-header">{h}</div>
    {/each}

    {#each gridDays as cell (cell.key)}
      <div
        class="mini-day"
        class:other-month={!cell.isCurrentMonth}
        class:today={cell.isToday}
      >
        {cell.date}
      </div>
    {/each}
  </div>
</div>

<style>
  .mini-calendar {
    padding: 4px 8px 8px;
  }

  .mini-nav {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 6px;
  }

  .mini-month-label {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .nav-btn {
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    padding: 2px 6px;
    border-radius: var(--radius);
    font-size: 14px;
    line-height: 1;
  }

  .nav-btn:hover {
    background: var(--bg-tertiary);
    color: var(--text-primary);
  }

  .mini-grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 1px;
  }

  .mini-header {
    font-size: 10px;
    font-weight: 600;
    color: var(--text-muted);
    text-align: center;
    padding: 2px 0;
  }

  .mini-day {
    font-size: 11px;
    text-align: center;
    padding: 3px 1px;
    border-radius: 3px;
    color: var(--text-primary);
    cursor: default;
    line-height: 1.4;
  }

  .mini-day.other-month {
    opacity: 0.35;
  }

  .mini-day.today {
    background: var(--accent);
    color: #fff;
    font-weight: 700;
    border-radius: 50%;
  }
</style>
