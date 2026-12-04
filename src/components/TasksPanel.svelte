<script lang="ts">
  import { api, errorText, isConflict, type TaskHit } from '../lib/ipc'
  import { settings } from '../lib/stores/settings.svelte'
  import { tabs } from '../lib/stores/tabs.svelte'
  import { ui } from '../lib/stores/ui.svelte'
  import { workspace } from '../lib/stores/workspace.svelte'

  let hits = $state<TaskHit[]>([])
  let loading = $state(false)
  let filter = $state('')
  let seq = 0

  const hasFolders = $derived(workspace.roots.length > 0 || (settings.value?.watch.folders.length ?? 0) > 0)
  const shown = $derived(hits.filter((h) => !filter.trim() || `${h.text} ${h.rel}`.toLowerCase().includes(filter.trim().toLowerCase())))
  /** Tasks grouped by file, in the order the scan found them. */
  const files = $derived.by(() => {
    const out: { path: string; rel: string; tasks: TaskHit[] }[] = []
    for (const h of shown) {
      const last = out[out.length - 1]
      if (last?.path === h.path) last.tasks.push(h)
      else out.push({ path: h.path, rel: h.rel, tasks: [h] })
    }
    return out
  })

  async function refresh() {
    const my = ++seq
    loading = true
    try {
      const list = await api.listTasks($state.snapshot(workspace.roots))
      if (my === seq) hits = list
    } catch (e) {
      ui.say(`Couldn't list tasks: ${errorText(e)}`)
    } finally {
      if (my === seq) loading = false
    }
  }

  // Rescan half a second after the last file event, and whenever the folders change.
  $effect(() => {
    void workspace.changeSeq
    void workspace.roots.length
    void settings.value?.watch.folders.length
    const h = setTimeout(refresh, 500)
    return () => clearTimeout(h)
  })

  /** Ticks the task in its file. The scan's modification time guards against overwriting a newer file. */
  async function tick(h: TaskHit, box: HTMLInputElement) {
    // Any path that writes nothing puts the box back, so it never shows ticked over an unchanged file.
    if (!settings.value?.editing.allowEdits) {
      box.checked = false
      return ui.say('Editing is off. Turn it on in Settings, Editing.')
    }
    try {
      const saved = await api.toggleTask(h.path, h.line, true, h.mtimeMs)
      // The other tasks in this file now carry the new modification time, so ticking a second one at once works.
      hits = hits.filter((x) => x !== h).map((x) => (x.path === h.path ? { ...x, mtimeMs: saved.mtimeMs } : x))
      tabs.reloadPath(h.path)
      refresh()
    } catch (e) {
      box.checked = false
      ui.say(isConflict(e) ? 'The file changed since the last scan. The list is refreshed; try again.' : errorText(e))
      refresh()
    }
  }

  function open(h: TaskHit) {
    ui.page = null
    tabs.open(h.path, { scrollLine: h.line }).then(() => tabs.jumpTo(tabs.indexOf(h.path), h.line))
  }
</script>

<div class="tasks">
  <div class="tasks-bar">
    <input bind:value={filter} placeholder="Filter tasks" spellcheck="false" />
    <button class="icon-btn" title="Rescan" aria-label="Rescan tasks" onclick={refresh}>↻</button>
  </div>
  {#if !hasFolders}
    <div class="row muted">Open or watch a folder to list its open tasks.</div>
  {:else if loading && !hits.length}
    <div class="row muted">Scanning…</div>
  {:else if !files.length}
    <div class="row muted">{filter.trim() ? 'No tasks match' : 'No open tasks'}</div>
  {:else}
    <div class="row muted tasks-count">{shown.length} open {shown.length === 1 ? 'task' : 'tasks'} in {files.length} {files.length === 1 ? 'file' : 'files'}</div>
  {/if}
  {#each files as f (f.path)}
    <div class="task-file" title={f.path}>{f.rel}<span class="badge">{f.tasks.length}</span></div>
    {#each f.tasks as h (h.line)}
      <div class="task-row">
        <input type="checkbox" title="Tick in the file" onchange={(e) => tick(h, e.currentTarget)} />
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <span class="label" title={`${h.text}\nLine ${h.line}. Click to open.`} onclick={() => open(h)}>{h.text || '(empty task)'}</span>
      </div>
    {/each}
  {/each}
</div>
