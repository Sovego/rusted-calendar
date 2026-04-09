<script lang="ts">
  import MiniCalendar from "./MiniCalendar.svelte";
  import CalendarList from "./CalendarList.svelte";
</script>

<aside class="left-sidebar">
  <div class="sidebar-section">
    <MiniCalendar />
  </div>

  <div class="sidebar-section">
    <div class="section-label">CALENDARS</div>
    <CalendarList />
  </div>

  <div class="sidebar-section">
    <div class="section-label">ACCOUNTS</div>
    <p class="placeholder-text">No accounts connected</p>
  </div>
</aside>

<style>
  .left-sidebar {
    width: var(--sidebar-width);
    background: var(--bg-secondary);
    border-right: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    flex-shrink: 0;
  }

  .sidebar-section {
    padding: 10px 0;
    border-bottom: 1px solid var(--border);
  }

  .sidebar-section:last-child {
    border-bottom: none;
  }

  .section-label {
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.08em;
    color: var(--text-muted);
    padding: 0 12px 6px;
    text-transform: uppercase;
  }

  .placeholder-text {
    font-size: 12px;
    color: var(--text-muted);
    padding: 4px 12px;
  }
</style>
