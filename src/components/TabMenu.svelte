<script lang="ts">
  import { scale } from 'svelte/transition'
  import { revealItemInDir } from '@tauri-apps/plugin-opener'
  import { api, errorText } from '../lib/ipc'
  import { motion } from '../lib/motion'
  import { settings } from '../lib/stores/settings.svelte'
  import { tabs, type Tab } from '../lib/stores/tabs.svelte'
  import { ui } from '../lib/stores/ui.svelte'
  import { workspace } from '../lib/stores/workspace.svelte'
  import Icon from './Icon.svelte'

  type Props = {
    index: number
    x: number
    y: number
    onclose: () => void
    /** Resolves false when the user cancels, for example at the unsaved-changes prompt. */
    onclosetab: (i: number, force?: boolean) => Promise<boolean>
  }
  let { index, x, y, onclose, onclosetab }: Props = $props()

  const tab = $derived(tabs.tabs[index])
  // Closing several tabs skips pinned ones, the same as Ctrl+W.
  const others = $derived(tabs.tabs.filter((t, j) => j !== index && !t.pinned))
  const left = $derived(tabs.tabs.filter((t, j) => j < index && !t.pinned))
  const right = $derived(tabs.tabs.filter((t, j) => j > index && !t.pinned))

  // Keeps the menu inside the window when it opens near the right or bottom edge.
  let menu: HTMLDivElement
  let pos = $state({ x: 0, y: 0 })
  $effect(() => {
    const r = menu.getBoundingClientRect()
    pos = { x: Math.min(x, innerWidth - r.width - 4), y: Math.min(y, innerHeight - r.height - 4) }
  })

  const short = (s: string) => (s.length > 15 ? s.slice(0, 12) + '...' : s)

  // Each action reads the tab before onclose(), which unmounts this menu and its props.
  async function closeThis() {
    const t = tab
    onclose()
    if (t.pinned) {
      const choice = await ui.confirm(`"${short(tabs.title(t))}" is a pinned tab. Are you sure you want to close it?`, ['Close tab', 'Cancel'])
      if (choice !== 'Close tab') return
    }
    await onclosetab(tabs.tabs.indexOf(t), true)
  }

  async function closeAll(list: Tab[]) {
    onclose()
    for (const t of list) {
      const j = tabs.tabs.indexOf(t)
      if (j >= 0 && !(await onclosetab(j))) return
    }
  }

  function togglePin() {
    const j = tabs.tabs.indexOf(tab)
    onclose()
    tabs.togglePin(j)
  }

  /** Runs a menu action on this tab after the menu closes. */
  function act(run: (t: Tab) => unknown) {
    const t = tab
    onclose()
    Promise.resolve(run(t)).catch((e) => ui.say(errorText(e)))
  }

  const copyPath = (t: Tab) => navigator.clipboard.writeText(t.path).then(() => ui.say('Path copied'))
  const reveal = (t: Tab) => revealItemInDir(t.path)
  const openInEditor = (t: Tab) =>
    api.openInEditor(t.path, Math.max(1, t.scrollLine)).catch((e) => ui.say(`Editor command not found. Check Settings, Editing. (${errorText(e)})`))
  function showInTree(t: Tab) {
    if (settings.value && !settings.value.explorer.showExplorer) {
      settings.value.explorer.showExplorer = true
      settings.changed()
    }
    ui.leftView = 'explorer'
    workspace.reveal(t.path)
  }
  function toggleSplit(t: Tab) {
    if (tabs.split === t.id) return tabs.closeSplit()
    if (t === tabs.current) {
      if (!tabs.openSplit()) ui.say('Open a second tab to use split view.')
    } else tabs.openSplit(tabs.tabs.indexOf(t))
  }
  function toggleBookmark(t: Tab) {
    ui.say(tabs.toggleBookmark(t.path) ? 'Bookmarked. Ctrl+P, then * lists bookmarks.' : 'Bookmark removed')
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && onclose()} />
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="tablist-backdrop" onclick={onclose} oncontextmenu={(e) => { e.preventDefault(); onclose() }}></div>
<div class="ctxmenu" role="menu" bind:this={menu} style:left="{pos.x}px" style:top="{pos.y}px"
  transition:scale={{ start: 0.97, duration: motion.fast(), easing: motion.ease }}>
  <button role="menuitem" onclick={closeThis}><span>Close</span>{#if !tab.pinned}<span class="muted">Ctrl+W</span>{/if}</button>
  <button role="menuitem" disabled={!others.length} onclick={() => closeAll(others)}>Close others</button>
  <button role="menuitem" disabled={!left.length} onclick={() => closeAll(left)}>Close to the left</button>
  <button role="menuitem" disabled={!right.length} onclick={() => closeAll(right)}>Close to the right</button>
  <div class="sep"></div>
  <button role="menuitem" onclick={() => act(toggleSplit)}>
    <span>{tab.id === tabs.split ? 'Close split view' : tab === tabs.current ? 'Split with the last tab' : 'Open in split view'}</span><span class="muted">Ctrl+\</span>
  </button>
  <button role="menuitem" onclick={() => act(toggleBookmark)}><span>{tabs.isBookmarked(tab.path) ? 'Remove bookmark' : 'Bookmark'}</span><span class="muted">Ctrl+D</span></button>
  <div class="sep"></div>
  <button role="menuitem" onclick={() => act(copyPath)}>Copy path</button>
  <button role="menuitem" onclick={() => act(reveal)}>Reveal in File Explorer</button>
  <button role="menuitem" onclick={() => act(showInTree)}>Show in the explorer panel</button>
  <button role="menuitem" onclick={() => act(openInEditor)}><span>Open in editor</span><span class="muted">F4</span></button>
  <div class="sep"></div>
  <button role="menuitem" onclick={togglePin}>
    <span class="with-icon"><Icon name={tab.pinned ? 'pinOff' : 'pin'} />{tab.pinned ? 'Unpin tab' : 'Pin tab'}</span>
  </button>
</div>
