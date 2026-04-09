<script lang="ts">
  let {
    onToggleLeft,
    onToggleRight,
  }: {
    onToggleLeft: () => void;
    onToggleRight: () => void;
  } = $props();
</script>

<header class="topbar">
  <div class="topbar-left">
    <button class="icon-btn" onclick={onToggleLeft} title="Toggle sidebar">☰</button>
    <span class="app-title">Rusted Calendar</span>
  </div>

  <div class="topbar-center">
    <div class="view-switcher">
      <button class="view-btn active">Month</button>
      <button class="view-btn">Week</button>
      <button class="view-btn">Day</button>
    </div>
  </div>

  <div class="topbar-right">
    <button class="icon-btn" title="Notifications">🔔</button>
    <button class="icon-btn" onclick={onToggleRight} title="Toggle tasks">☑</button>
    <button class="icon-btn" title="Settings">⚙</button>
  </div>
</header>

<style>
  .topbar {
    height: var(--topbar-height);
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 12px;
    flex-shrink: 0;
    gap: 12px;
  }

  .topbar-left {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: 1;
  }

  .topbar-center {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .topbar-right {
    display: flex;
    align-items: center;
    gap: 4px;
    flex: 1;
    justify-content: flex-end;
  }

  .app-title {
    font-weight: 600;
    font-size: 15px;
    color: var(--text-primary);
    white-space: nowrap;
  }

  .icon-btn {
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    padding: 6px 8px;
    border-radius: var(--radius);
    font-size: 16px;
    line-height: 1;
    transition: background 0.15s, color 0.15s;
  }

  .icon-btn:hover {
    background: var(--bg-tertiary);
    color: var(--text-primary);
  }

  .view-switcher {
    display: flex;
    background: var(--bg-primary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }

  .view-btn {
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    padding: 5px 12px;
    font-size: 13px;
    transition: background 0.15s, color 0.15s;
  }

  .view-btn:hover {
    background: var(--bg-tertiary);
    color: var(--text-primary);
  }

  .view-btn.active {
    background: var(--accent);
    color: #fff;
  }
</style>
