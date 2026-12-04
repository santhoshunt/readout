import { save } from '@tauri-apps/plugin-dialog'
import { api, baseName, errorText } from './ipc'
import { applyTheme } from './theme/elements'
import { settings } from './stores/settings.svelte'
import { ui } from './stores/ui.svelte'

function toDataUrl(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const r = new FileReader()
    r.onload = () => resolve(String(r.result))
    r.onerror = () => reject(r.error)
    r.readAsDataURL(blob)
  })
}

async function inline(url: string): Promise<string | null> {
  try {
    const res = await fetch(url)
    return res.ok ? await toDataUrl(await res.blob()) : null
  } catch {
    return null
  }
}

/**
 * The page's own stylesheets as text. KaTeX font files are embedded only when the document has math,
 * because they add a few hundred KB.
 */
async function collectCss(withFonts: boolean): Promise<string> {
  let css = ''
  for (const sheet of Array.from(document.styleSheets)) {
    let rules: CSSRuleList
    try {
      rules = sheet.cssRules
    } catch {
      continue
    }
    for (const rule of Array.from(rules)) {
      let text = rule.cssText
      if (rule instanceof CSSFontFaceRule) {
        if (!withFonts) continue
        const base = sheet.href ?? location.href
        for (const m of text.matchAll(/url\("?([^")]+)"?\)/g)) {
          const data = await inline(new URL(m[1], base).href)
          if (data) text = text.replace(m[0], `url("${data}")`)
        }
      }
      css += text + '\n'
    }
  }
  return css
}

/** Saves the rendered document as one self-contained .html file: styles, diagrams, math and images included. */
export async function exportHtml(root: HTMLElement, sourcePath: string) {
  const dest = await save({
    title: 'Export as HTML',
    defaultPath: sourcePath.replace(/\.(md|markdown)$/i, '') + '.html',
    filters: [{ name: 'Web page', extensions: ['html'] }],
  })
  if (!dest) return
  ui.say('Exporting…')
  try {
    const clone = root.cloneNode(true) as HTMLElement
    clone.querySelectorAll('.copy, .heading-link, pre.diagram[style*="none"]').forEach((n) => n.remove())
    for (const img of Array.from(clone.querySelectorAll('img'))) {
      const data = await inline(img.src)
      if (data) img.src = data
    }
    const css = await collectCss(!!clone.querySelector('.katex'))
    const vars = document.documentElement.style.cssText
    const theme = document.documentElement.dataset.theme ?? 'dark'
    const title = baseName(sourcePath).replace(/\.(md|markdown)$/i, '')
    const html = `<!doctype html>
<html lang="en" data-theme="${theme}" style="${vars.replace(/"/g, '&quot;')}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${title.replace(/</g, '&lt;')}</title>
<style>${css}</style>
<style>html, body { height: auto; overflow: auto; } body { background: var(--el-pageBg); user-select: text; } .md img { cursor: default; }</style>
</head>
<body>
<main class="md">${clone.innerHTML}</main>
</body>
</html>
`
    await api.writeExport(dest, html)
    ui.say(`Exported to ${dest}`)
  } catch (e) {
    ui.say(`Export failed: ${errorText(e)}`)
  }
}

/**
 * Saves the document as a PDF file without the print dialog. WebView2 prints with the same print
 * stylesheet as window.print(), so only the document shows, in the light theme.
 */
/**
 * Resolves once every diagram in `root` is drawn (its source hidden) or has given up with an error or
 * note, or after `ms`. Diagrams redraw one at a time when the theme changes.
 */
async function diagramsSettled(root: HTMLElement, ms = 15000) {
  const until = Date.now() + ms
  const pending = () =>
    [...root.querySelectorAll<HTMLElement>('pre.diagram')].some((p) => {
      if (p.style.display === 'none') return false
      const next = p.nextElementSibling
      return !(next?.classList.contains('diagram-error') || next?.classList.contains('diagram-note'))
    })
  await new Promise((r) => setTimeout(r, 150))
  while (pending() && Date.now() < until) await new Promise((r) => setTimeout(r, 100))
}

export async function exportPdf(sourcePath: string, root: HTMLElement | null) {
  const dest = await save({
    title: 'Export as PDF',
    defaultPath: sourcePath.replace(/\.(md|markdown)$/i, '') + '.pdf',
    filters: [{ name: 'PDF document', extensions: ['pdf'] }],
  })
  if (!dest) return
  ui.say('Saving PDF…')
  const s = settings.value
  // applyTheme sends the theme event, so diagrams redraw in the light colors; wait for them before printing.
  if (s) applyTheme('light', s.colors)
  if (root) await diagramsSettled(root)
  try {
    await api.printPdf(dest)
    ui.say(`Saved ${dest}`)
  } catch (e) {
    ui.say(`PDF export failed: ${errorText(e)}. Ctrl+Alt+P prints instead.`)
  } finally {
    settings.apply()
  }
}

/** Saves a rendered diagram as an SVG file, or as a PNG drawn from that SVG at twice its size. */
export async function exportDiagram(svg: SVGSVGElement, sourcePath: string, format: 'svg' | 'png') {
  const base = sourcePath.replace(/\.(md|markdown)$/i, '') + '-diagram'
  const dest = await save({
    title: `Save diagram as ${format.toUpperCase()}`,
    defaultPath: `${base}.${format}`,
    filters: [{ name: format === 'svg' ? 'SVG image' : 'PNG image', extensions: [format] }],
  })
  if (!dest) return
  const clone = svg.cloneNode(true) as SVGSVGElement
  clone.setAttribute('xmlns', 'http://www.w3.org/2000/svg')
  // A diagram that isn't laid out (in a hidden tab) has no on-screen size; its viewBox still has one.
  const rect = svg.getBoundingClientRect()
  const vb = svg.viewBox.baseVal
  const box = rect.width > 0 ? rect : { width: vb?.width || 800, height: vb?.height || 600 }
  // Mermaid writes width="100%"; a saved file needs real pixel sizes.
  clone.setAttribute('width', String(Math.round(box.width)))
  clone.setAttribute('height', String(Math.round(box.height)))
  clone.style.removeProperty('max-width')
  const bg = getComputedStyle(svg.closest('.diagram-out') ?? svg).backgroundColor
  const text = new XMLSerializer().serializeToString(clone)
  try {
    if (format === 'svg') {
      await api.writeExport(dest, text)
    } else {
      const img = new Image()
      img.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(text)
      await img.decode()
      const canvas = document.createElement('canvas')
      canvas.width = Math.round(box.width * 2)
      canvas.height = Math.round(box.height * 2)
      const ctx = canvas.getContext('2d')!
      ctx.fillStyle = bg && bg !== 'rgba(0, 0, 0, 0)' ? bg : '#ffffff'
      ctx.fillRect(0, 0, canvas.width, canvas.height)
      ctx.drawImage(img, 0, 0, canvas.width, canvas.height)
      // Mermaid labels use HTML inside the SVG, which the browser refuses to read back from a canvas.
      const blob = await new Promise<Blob | null>((r) => canvas.toBlob(r, 'image/png'))
      if (!blob) throw new Error('the browser could not encode the image')
      await api.writeExportBytes(dest, [...new Uint8Array(await blob.arrayBuffer())])
    }
    ui.say(`Saved ${dest}`)
  } catch (e) {
    ui.say(format === 'png' ? `This diagram can't be saved as PNG (${errorText(e)}). Save it as SVG instead.` : `Couldn't save the diagram: ${errorText(e)}`)
  }
}

/**
 * Opens the print dialog, where "Microsoft Print to PDF" or "Save as PDF" makes a PDF. Printing uses the
 * light theme so a dark-mode reader doesn't print white text on black.
 */
export function printDocument() {
  const s = settings.value
  if (s) applyTheme('light', s.colors)
  const restore = () => {
    window.removeEventListener('afterprint', restore)
    settings.apply()
  }
  window.addEventListener('afterprint', restore)
  window.print()
}
