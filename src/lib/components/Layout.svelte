<script lang="ts">
  import type { Snippet } from "svelte";
  import TopBar from "./TopBar.svelte";
  import LeftSidebar from "./LeftSidebar.svelte";
  import RightSidebar from "./RightSidebar.svelte";
  import StatusBar from "./StatusBar.svelte";

  let { children }: { children: Snippet } = $props();

  let leftOpen = $state(true);
  let rightOpen = $state(true);
</script>

<div class="layout">
  <TopBar
    onToggleLeft={() => (leftOpen = !leftOpen)}
    onToggleRight={() => (rightOpen = !rightOpen)}
  />

  <div class="main">
    {#if leftOpen}
      <LeftSidebar />
    {/if}

    <div class="content">
      {@render children()}
    </div>

    {#if rightOpen}
      <RightSidebar />
    {/if}
  </div>

  <StatusBar />
</div>

<style>
  .layout {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
  }

  .main {
    display: flex;
    flex-direction: row;
    flex: 1;
    overflow: hidden;
    min-height: 0;
  }

  .content {
    flex: 1;
    overflow: auto;
    background: var(--bg-primary);
    min-width: 0;
  }
</style>
