<script lang="ts">
  import { scale } from 'svelte/transition'
  import type { Command } from '../lib/commands'
  import { motion } from '../lib/motion'

  type Props = {
    commands: Command[]
    /** Right edge and bottom of the button the menu opens from. */
    right: number
    top: number
    onclose: () => void
  }
  let { commands, right, top, onclose }: Props = $props()

  // Actions that are otherwise reachable only by shortcut, right-click or the command palette. null is a separator.
  const ids = ['toggleSplit', 'toggleBookmark', 'showBookmarks', 'showTasks', null, 'exportPdf', 'exportHtml', 'print', 'present', null, 'toggleFitWidth', 'commandPalette']
  const items = $derived(ids.map((id) => (id === null ? null : commands.find((c) => c.id === id))).filter((c) => c !== undefined))

  function run(c: Command) {
    onclose()
    c.run()
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && onclose()} />
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="tablist-backdrop" onclick={onclose} oncontextmenu={(e) => { e.preventDefault(); onclose() }}></div>
<div class="ctxmenu more-menu" role="menu" style:right="{right}px" style:top="{top}px"
  transition:scale={{ start: 0.97, duration: motion.fast(), easing: motion.ease }}>
  {#each items as c}
    {#if c}
      <button role="menuitem" onclick={() => run(c)}><span>{c.label}</span>{#if c.keys}<span class="muted">{c.keys}</span>{/if}</button>
    {:else}
      <div class="sep"></div>
    {/if}
  {/each}
</div>
