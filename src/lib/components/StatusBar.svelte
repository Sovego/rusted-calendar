<div class="statusbar">
  <span class="status-online">● Online</span>
  <span class="status-right">
    <span>Last sync: never</span>
    <span>0 pending changes</span>
  </span>
</div>

<style>
  .statusbar {
    height: var(--statusbar-height);
    background: var(--bg-secondary);
    border-top: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 12px;
    font-size: 12px;
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .status-online {
    color: var(--success);
  }

  .status-right {
    display: flex;
    gap: 16px;
  }
</style>
