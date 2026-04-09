<script lang="ts">
  import TaskPanel from "./TaskPanel.svelte";
</script>

<aside class="right-sidebar">
  <div class="sidebar-section">
    <div class="section-label">TASKS</div>
    <TaskPanel />
  </div>

  <div class="sidebar-section">
    <div class="section-label">TAGS</div>
    <p class="placeholder-text">No tags yet</p>
  </div>
</aside>

<style>
  .right-sidebar {
    width: var(--task-panel-width);
    background: var(--bg-secondary);
    border-left: 1px solid var(--border);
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
