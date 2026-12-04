<script lang="ts">
  import { fade, scale } from 'svelte/transition'
  import { motion } from '../lib/motion'
  import { api, baseName, type PaletteHit, type RenderedDoc } from '../lib/ipc'
  import type { Command } from '../lib/commands'
  import { documentHtml } from '../lib/render/enhance'
  import { tabs } from '../lib/stores/tabs.svelte'
  import { ui } from '../lib/stores/ui.svelte'
  import { workspace } from '../lib/stores/workspace.svelte'

  type Props = { commands: Command[] }
  let { commands }: Props = $props()

  /** `mark` is a [start, end) range of the label to highlight; without it the query letters are highlighted. */
  type Item = { label: string; detail: string; keys?: string; path?: string; line?: number | null; run?: () => void; mark?: [number, number] }

  let query = $state(ui.paletteInitial)
  let items = $state<Item[]>([])
  let sel = $state(0)
  let preview = $state<RenderedDoc | null>(null)
  let input: HTMLInputElement
  let previewBox: HTMLDivElement
  const cache = new Map<string, RenderedDoc>()
  let seq = 0

  const prefixes: Record<string, string> = { '>': 'commands', '@': 'here', '#': 'headings', '?': 'text', '%': 'tabs', '*': 'bookmarks' }
  const mode = $derived(prefixes[query[0]] ?? 'files')
  const body = $derived(query.replace(/^[>@#?%*]\s*/, ''))
  let textTimer: ReturnType<typeof setTimeout> | undefined

  /**
   * Splits a label into plain and highlighted runs: the query as one run when the label contains it,
   * otherwise each query letter in order, the way the fuzzy match found them.
   */
  function segments(label: string, q: string, mark?: [number, number]): { text: string; hit: boolean }[] {
    let ranges: [number, number][] = []
    if (mark && mark[1] > mark[0]) ranges = [mark]
    else if (q.trim()) {
      const t = label.toLowerCase()
      const needle = q.trim().toLowerCase()
      const at = t.indexOf(needle)
      if (at >= 0) ranges = [[at, at + needle.length]]
      else {
        let i = 0
        for (const c of needle.replace(/\s+/g, '')) {
          const j = t.indexOf(c, i)
          if (j < 0) { ranges = []; break }
          ranges.push([j, j + 1])
          i = j + 1
        }
      }
    }
    const out: { text: string; hit: boolean }[] = []
    let pos = 0
    for (const [s, e] of ranges) {
      if (s > pos) out.push({ text: label.slice(pos, s), hit: false })
      out.push({ text: label.slice(s, e), hit: true })
      pos = e
    }
    if (pos < label.length) out.push({ text: label.slice(pos), hit: false })
    return out
  }

  /** Subsequence match for the small in-page lists; Rust ranks files and headings. */
  function fuzzy(text: string, q: string) {
    const t = text.toLowerCase()
    let i = 0
    for (const c of q.toLowerCase()) {
      i = t.indexOf(c, i)
      if (i < 0) return false
      i++
    }
    return true
  }

  $effect(() => {
    const my = ++seq
    const body = query.replace(/^[>@#?%*]\s*/, '')
    clearTimeout(textTimer)
    if (mode === 'text') {
      // search_text reads every file, so it waits for a pause in typing and at least two characters.
      if (body.trim().length < 2) items = []
      else textTimer = setTimeout(() => {
        api.searchText(body, workspace.roots, false).then((hits) => {
          if (my !== seq) return
          items = hits.slice(0, 200).map((h) => ({ label: h.text.trim() ? h.text : '(blank line)', detail: `${h.rel}:${h.line}`, path: h.path, line: h.line, mark: h.end > h.start ? [h.start, h.end] : undefined }))
        })
      }, 250)
    } else if (mode === 'tabs') {
      items = tabs.tabs.filter((t) => fuzzy(t.path, body)).map((t) => ({ label: baseName(t.path), detail: t.path, path: t.path }))
    } else if (mode === 'bookmarks') {
      items = tabs.bookmarks.filter((b) => fuzzy(b, body)).map((b) => ({ label: baseName(b), detail: b, path: b }))
    } else if (mode === 'commands') {
      items = commands.filter((c) => fuzzy(c.label, body)).map((c) => ({ label: c.label, detail: '', keys: c.keys, run: c.run }))
    } else if (mode === 'here') {
      const t = tabs.current
      items = (t?.doc?.headings ?? []).filter((h) => fuzzy(h.text, body)).map((h) => ({ label: h.text, detail: `H${h.level}`, path: t!.path, line: h.line }))
    } else {
      const recent = mode === 'files' && !body
      if (recent) {
        items = tabs.recentFiles.map((r) => ({ label: baseName(r.path), detail: r.path, path: r.path }))
      }
      api.paletteQuery(body, mode === 'headings' ? 'headings' : 'files', workspace.roots).then((hits: PaletteHit[]) => {
        if (my !== seq) return
        const found = hits.map((h) => ({ label: h.label, detail: h.detail, path: h.path, line: h.line }))
        items = recent ? [...items, ...found.filter((f) => !items.some((i) => i.path === f.path))] : found
      })
    }
    sel = 0
  })

  $effect(() => {
    const it = items[sel]
    if (!it?.path) {
      preview = null
      return
    }
    const path = it.path
    const hit = cache.get(path)
    if (hit) preview = hit
    else api.renderFile(path).then((d) => { cache.set(path, d); if (items[sel]?.path === path) preview = d }).catch(() => (preview = null))
  })

  $effect(() => {
    const it = items[sel]
    if (!preview || !previewBox) return
    previewBox.innerHTML = documentHtml(preview)
    const line = it?.line
    if (line) {
      const target = [...previewBox.querySelectorAll<HTMLElement>('[data-sourcepos]')].find((el) => Number(el.dataset.sourcepos!.split(':')[0]) >= line)
      target?.scrollIntoView({ block: 'start' })
    } else previewBox.parentElement!.scrollTop = 0
  })

  $effect(() => {
    input?.focus()
  })

  function choose(it: Item | undefined, background = false) {
    if (!it) return
    ui.paletteOpen = false
    if (it.run) it.run()
    else if (it.path) {
      ui.page = null
      tabs.open(it.path, { background, scrollLine: it.line ?? undefined }).then(() => {
        if (it.line) tabs.jumpTo(tabs.indexOf(it.path!), it.line)
      })
    }
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape') ui.paletteOpen = false
    else if (e.key === 'ArrowDown') { sel = Math.min(items.length - 1, sel + 1); e.preventDefault() }
    else if (e.key === 'ArrowUp') { sel = Math.max(0, sel - 1); e.preventDefault() }
    else if (e.key === 'Enter') choose(items[sel], e.ctrlKey)
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="overlay" onclick={() => (ui.paletteOpen = false)} transition:fade={{ duration: motion.fast() }}>
  <div class="palette" onclick={(e) => e.stopPropagation()} transition:scale={{ start: 0.97, duration: motion.dur(), easing: motion.ease }}>
    <input bind:this={input} bind:value={query} onkeydown={onKey} placeholder="Search files, or type > commands, @ headings here, # all headings, ? text, % open tabs, * bookmarks" spellcheck="false" />
    <div class="split">
      <div class="results">
        {#each items as it, i (i)}
          <div class="hit" class:sel={i === sel} class:text-hit={mode === 'text'} onmouseenter={() => (sel = i)} onclick={() => choose(it)}>
            <span class="label">{#each segments(it.label, body, it.mark) as seg, k (k)}{#if seg.hit}<mark>{seg.text}</mark>{:else}{seg.text}{/if}{/each}</span>
            <span class="detail">{it.detail}</span>
            {#if it.keys}<kbd>{it.keys}</kbd>{/if}
          </div>
        {:else}
          <div class="hint">{mode === 'text' && body.trim().length < 2 ? 'Type at least two characters to search the text of every file' : mode === 'bookmarks' && !tabs.bookmarks.length ? 'No bookmarks yet. Ctrl+D bookmarks the current file.' : 'No matches'}</div>
        {/each}
      </div>
      <div class="preview">
        <div class="md" bind:this={previewBox}></div>
      </div>
    </div>
    <div class="hint">Enter opens · Ctrl+Enter opens in background · Esc closes</div>
  </div>
</div>
