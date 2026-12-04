<script lang="ts">
  import { scale } from 'svelte/transition'
  import { dirName } from '../lib/ipc'
  import { motion } from '../lib/motion'
  import { tabs } from '../lib/stores/tabs.svelte'
  import { ui } from '../lib/stores/ui.svelte'

  type Props = { onpick: (id: number) => void }
  let { onpick }: Props = $props()

  const rows = $derived((ui.switcher?.ids ?? []).map((id) => tabs.tabs.find((t) => t.id === id)).filter((t) => !!t))
  /** Highlight by id, so a tab closed while the switcher is open doesn't shift it onto another row. */
  const selId = $derived(ui.switcher ? ui.switcher.ids[ui.switcher.sel] : -1)
</script>

<!-- Hold Ctrl and press Tab to move down, Shift+Tab to move up; releasing Ctrl opens the highlighted tab. -->
<div class="switcher" role="listbox" aria-label="Recently used tabs" transition:scale={{ start: 0.97, duration: motion.fast(), easing: motion.ease }}>
  {#each rows as t (t.id)}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div class="row" role="option" aria-selected={t.id === selId} class:selected={t.id === selId}
      tabindex="-1" onclick={() => onpick(t.id)}>
      <span class="label">{tabs.title(t)}{t.dirty ? ' ●' : ''}</span>
      <span class="muted">{dirName(t.path)}</span>
    </div>
  {/each}
  <div class="hint">Tab and Shift+Tab move · release Ctrl to open · click a row to pick it</div>
</div>
