<script lang="ts">
  import { fly } from 'svelte/transition'
  import { pathKey } from '../lib/ipc'
  import { motion } from '../lib/motion'
  import { settings } from '../lib/stores/settings.svelte'
  import { tabs } from '../lib/stores/tabs.svelte'
  import { ui } from '../lib/stores/ui.svelte'
  import { workspace } from '../lib/stores/workspace.svelte'
  import type { Command } from '../lib/commands'
  import Icon from './Icon.svelte'
  import MoreMenu from './MoreMenu.svelte'
  import TabList from './TabList.svelte'
  import TabMenu from './TabMenu.svelte'

  type Props = { onclosetab: (i: number, force?: boolean) => Promise<boolean>; commands: Command[] }
  let { onclosetab, commands }: Props = $props()

  let dragFrom = -1
  let strip: HTMLDivElement
  let listOpen = $state(false)
  let more = $state<{ right: number; top: number } | null>(null)

  function toggleMore(e: MouseEvent) {
    if (more) return (more = null)
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect()
    more = { right: innerWidth - r.right, top: r.bottom + 4 }
  }
  let menu = $state<{ index: number; x: number; y: number } | null>(null)

  const pageNames: Record<string, string> = { settings: 'Settings', appearance: 'Element colors', diff: 'Changes' }

  function onMenu(e: MouseEvent, i: number) {
    e.preventDefault()
    menu = { index: i, x: e.clientX, y: e.clientY }
  }

  // A vertical wheel over the tab strip scrolls it sideways, like a browser.
  function onWheel(e: WheelEvent) {
    if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) {
      strip.scrollLeft += e.deltaY
      e.preventDefault()
    }
  }

  function toggle(which: 'showExplorer' | 'showOutline') {
    if (!settings.value) return
    settings.value.explorer[which] = !settings.value.explorer[which]
    settings.changed()
  }

  // Keep the active tab in view when it changes from the keyboard or the tab list.
  $effect(() => {
    void tabs.active
    strip?.querySelector('.tab.active')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  })
</script>

<div class="tabbar">
  <div class="tabs" bind:this={strip} onwheel={onWheel}>
    {#each tabs.tabs as t, i (t.id)}
      {@const unseen = workspace.unseen[pathKey(t.path)]}
      {@const hint = tabs.hint(t)}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        class="tab"
        class:active={i === tabs.active && !ui.page}
        class:split-right={t.id === tabs.split && !ui.page}
        class:deleted={t.deleted}
        title={t.path}
        draggable="true"
        in:fly={{ y: -4, duration: motion.dur(), easing: motion.ease }}
        ondragstart={() => (dragFrom = i)}
        ondragover={(e) => e.preventDefault()}
        ondrop={() => tabs.move(dragFrom, i)}
        onclick={() => {
          ui.page = null
          tabs.activate(i)
        }}
        onauxclick={(e) => e.button === 1 && onclosetab(i)}
        oncontextmenu={(e) => onMenu(e, i)}
      >
        {#if unseen}<span class="dot" class:changed={unseen === 'changed'}></span>{/if}
        <span class="name">{tabs.title(t)}</span>
        {#if hint}<span class="hint" title={t.path}>{hint}</span>{/if}
        {#if t.dirty}
          <span class="dirty" title="Unsaved changes (Ctrl+S saves)">●</span>
        {:else if t.pinned}
          <button class="x pin" aria-label="Unpin tab" title="Pinned. Click to unpin." onclick={(e) => { e.stopPropagation(); tabs.togglePin(i) }}><Icon name="pin" /></button>
        {:else}
          <button class="x" aria-label="Close tab" onclick={(e) => { e.stopPropagation(); onclosetab(i) }}>✕</button>
        {/if}
      </div>
    {/each}
    {#if ui.page}
      <div class="tab active" in:fly={{ y: -4, duration: motion.dur(), easing: motion.ease }}>
        <span class="name">{pageNames[ui.page]}</span>
        <button class="x" aria-label="Close page" onclick={() => (ui.page = null)}>✕</button>
      </div>
    {/if}
  </div>
  <div class="tools">
    <button class="icon-btn" class:on={settings.value?.explorer.showExplorer} aria-label="Toggle explorer" title="Toggle explorer (Ctrl+B)" onclick={() => toggle('showExplorer')}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><rect x="1.5" y="2.5" width="13" height="11" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.3" /><rect x="2" y="3" width="4" height="10" fill="currentColor" opacity={settings.value?.explorer.showExplorer ? 0.9 : 0.25} /></svg>
    </button>
    <button class="icon-btn" class:on={settings.value?.explorer.showOutline} aria-label="Toggle outline" title="Toggle outline (Ctrl+Alt+B)" onclick={() => toggle('showOutline')}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><rect x="1.5" y="2.5" width="13" height="11" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.3" /><rect x="10" y="3" width="4" height="10" fill="currentColor" opacity={settings.value?.explorer.showOutline ? 0.9 : 0.25} /></svg>
    </button>
    <button class="icon-btn" class:on={listOpen} aria-label="Open tabs" title="Open tabs" onclick={() => (listOpen = !listOpen)}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" /></svg>
    </button>
    <button class="icon-btn" class:on={!!more} aria-label="More actions" title="More actions" onclick={toggleMore}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="3.5" cy="8" r="1.4" fill="currentColor" /><circle cx="8" cy="8" r="1.4" fill="currentColor" /><circle cx="12.5" cy="8" r="1.4" fill="currentColor" /></svg>
    </button>
    <button class="icon-btn" class:on={ui.page === 'settings'} aria-label="Settings" title="Settings (Ctrl+,)" onclick={() => (ui.page = ui.page === 'settings' ? null : 'settings')}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><g fill="currentColor">{#each [0, 45, 90, 135, 180, 225, 270, 315] as a}<rect x="6.6" y="1" width="2.8" height="3.2" rx="0.6" transform="rotate({a} 8 8)" />{/each}</g><circle cx="8" cy="8" r="4.3" fill="none" stroke="currentColor" stroke-width="1.8" /><circle cx="8" cy="8" r="1.6" fill="none" stroke="currentColor" stroke-width="1.3" /></svg>
    </button>
  </div>
  {#if listOpen}<TabList onclose={() => (listOpen = false)} />{/if}
  {#if more}<MoreMenu {commands} {...more} onclose={() => (more = null)} />{/if}
  {#if menu}<TabMenu {...menu} onclose={() => (menu = null)} {onclosetab} />{/if}
</div>
