<script lang="ts">
  import { fade } from 'svelte/transition'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { openPath, openUrl } from '@tauri-apps/plugin-opener'
  import { dirName, errorText } from '../lib/ipc'
  import { motion } from '../lib/motion'
  import { tabs } from '../lib/stores/tabs.svelte'
  import { ui } from '../lib/stores/ui.svelte'

  /** The rendered document to present and its file; slides are its top-level blocks. */
  type Props = { source: HTMLElement; sourcePath: string }
  let { source, sourcePath }: Props = $props()

  let index = $state(0)
  let stage: HTMLDivElement
  let wasFullscreen = false

  function buildSlides(): HTMLElement[] {
    const slides: HTMLElement[] = []
    let slide = document.createElement('div')
    const blocks = Array.from(source.children)
    // Without a horizontal rule, each level 1 or 2 heading starts a slide, so a plan still presents in steps.
    const byHeading = !blocks.some((n) => n.tagName === 'HR')
    for (const node of blocks) {
      if (byHeading && /^H[12]$/.test(node.tagName) && slide.childElementCount) {
        slides.push(slide)
        slide = document.createElement('div')
      }
      if (node.tagName === 'HR') {
        if (slide.childElementCount) slides.push(slide)
        slide = document.createElement('div')
        continue
      }
      // Diagram sources are hidden behind their drawings; front matter is metadata, not a slide.
      if ((node as HTMLElement).style.display === 'none' || node.classList.contains('front-matter')) continue
      slide.appendChild(node.cloneNode(true))
    }
    if (slide.childElementCount) slides.push(slide)
    for (const s of slides) {
      s.querySelectorAll('.copy, .heading-link').forEach((n) => n.remove())
      s.querySelectorAll<HTMLInputElement>('input').forEach((i) => (i.disabled = true))
      s.querySelectorAll('.changed').forEach((n) => n.classList.remove('changed'))
    }
    return slides
  }

  const slides = buildSlides()

  $effect(() => {
    const s = slides[index]
    if (stage && s) {
      stage.replaceChildren(s)
      stage.scrollTop = 0
    }
  })

  $effect(() => {
    const win = getCurrentWindow()
    // A quick second F11 can end presentation before isFullscreen answers; then don't go full screen late.
    let disposed = false
    win.isFullscreen().then((f) => {
      wasFullscreen = f
      if (!f && !disposed) win.setFullscreen(true).catch(() => {})
    }).catch(() => {})
    return () => {
      disposed = true
      if (!wasFullscreen) win.setFullscreen(false).catch(() => {})
    }
  })

  const go = (n: number) => (index = Math.min(slides.length - 1, Math.max(0, n)))

  function onKey(e: KeyboardEvent) {
    const next = ['ArrowRight', 'ArrowDown', 'PageDown', ' ', 'Enter', 'n']
    const prev = ['ArrowLeft', 'ArrowUp', 'PageUp', 'Backspace', 'p']
    if (e.key === 'Escape' || e.key === 'F11') ui.presenting = false
    else if (next.includes(e.key)) go(index + 1)
    else if (prev.includes(e.key)) go(index - 1)
    else if (e.key === 'Home') go(0)
    else if (e.key === 'End') go(slides.length - 1)
    else return
    e.preventDefault()
    e.stopPropagation()
  }

  /**
   * Links are routed by hand: the slides are copies outside DocumentView, and a default link click would
   * navigate the whole window away from the app. Web links open in the browser, #anchors jump to their
   * slide, and file links leave presentation mode and open in a tab.
   */
  function followLink(a: HTMLAnchorElement) {
    const href = a.getAttribute('href') ?? ''
    if (/^(https?:|mailto:)/i.test(href)) return void openUrl(href).catch((e) => ui.say(errorText(e)))
    if (href.startsWith('#')) {
      const id = decodeURIComponent(href.slice(1))
      const at = slides.findIndex((s) => s.querySelector(`[id="${CSS.escape(id)}"]`))
      if (at >= 0) go(at)
      return
    }
    if (/^[a-z][a-z0-9+.-]*:/i.test(href) && !/^[a-zA-Z]:[\\/]/.test(href)) return
    const clean = decodeURIComponent(href.split('#')[0].split('?')[0])
    let path = clean
    if (!/^[a-zA-Z]:[\\/]/.test(clean)) {
      const parts = dirName(sourcePath).split(/[\\/]/)
      for (const seg of clean.split(/[\\/]/)) {
        if (seg === '..') parts.pop()
        else if (seg && seg !== '.') parts.push(seg)
      }
      path = parts.join('\\')
    }
    ui.presenting = false
    if (/\.(md|markdown)$/i.test(path)) tabs.open(path)
    else openPath(path).catch((e) => ui.say(errorText(e)))
  }

  /** A click on the left third goes back, anywhere else goes forward. Buttons and inputs keep working. */
  function onClick(e: MouseEvent) {
    const target = e.target as Element
    const a = target.closest('a')
    if (a) {
      e.preventDefault()
      return followLink(a)
    }
    if (target.closest('button, input')) return
    go(e.clientX < innerWidth / 3 ? index - 1 : index + 1)
  }
</script>

<svelte:window onkeydown={onKey} />
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="presentation" transition:fade={{ duration: motion.dur() }} onclick={onClick}>
  {#if !slides.length}
    <div class="md slide"><p>This document has nothing to present.</p></div>
  {/if}
  <div class="md slide" bind:this={stage}></div>
  <div class="slide-bar">
    <span>{slides.length ? index + 1 : 0} / {slides.length}</span>
    <span class="muted">← → to move · Esc to leave · Slides split at each horizontal rule (---), or at each top heading when there is none</span>
  </div>
</div>
