import { api, dirName, isUnder, pathKey, type FileStatus } from '../ipc'
import { settings } from './settings.svelte'

class WorkspaceStore {
  roots = $state<string[]>([])
  recentFolders = $state<string[]>([])
  expanded = $state<Record<string, boolean>>({})
  /** Unseen files under watched folders: path key -> status. */
  unseen = $state<Record<string, Exclude<FileStatus, 'seen'>>>({})
  /** Bumped per folder key when a file is created or removed there, so the tree reloads it. */
  dirVersion = $state<Record<string, number>>({})

  addRoot(path: string) {
    if (!this.roots.some((r) => pathKey(r) === pathKey(path))) this.roots.push(path)
    this.expanded[pathKey(path)] = true
    this.recentFolders = [path, ...this.recentFolders.filter((f) => pathKey(f) !== pathKey(path))].slice(0, 10)
  }

  /**
   * Shows a file in the explorer tree: expands every folder between its explorer root and the file,
   * adding the file's folder as a root when no root contains it, then scrolls the row into view.
   */
  reveal(path: string) {
    let root = this.roots.find((r) => isUnder(path, r)) ?? (settings.value?.watch.folders ?? []).find((f) => isUnder(path, f))
    if (!root) {
      root = dirName(path)
      this.addRoot(root)
    }
    const base = root.replace(/[\\/]+$/, '')
    this.expanded[pathKey(base)] = true
    let dir = base
    for (const seg of dirName(path).slice(base.length).split(/[\\/]/).filter(Boolean)) {
      dir = `${dir}\\${seg}`
      this.expanded[pathKey(dir)] = true
    }
    // Each folder level lists its files only after its parent has, so wait until the row exists (up to 3 s).
    const k = pathKey(path)
    let tries = 0
    const find = () => {
      const row = [...document.querySelectorAll<HTMLElement>('.panel .row[title]')].find((r) => pathKey(r.title) === k)
      if (row) row.scrollIntoView({ block: 'center' })
      else if (++tries < 15) setTimeout(find, 200)
    }
    setTimeout(find, 100)
  }

  removeRoot(path: string) {
    this.roots = this.roots.filter((r) => pathKey(r) !== pathKey(path))
  }

  isWatched(path: string) {
    return (settings.value?.watch.folders ?? []).some((f) => isUnder(path, f))
  }

  /** Adds the folder to the watch list or takes it off. The watcher effect in App picks up the change. */
  toggleWatch(path: string) {
    const w = settings.value?.watch
    if (!w) return
    const k = pathKey(path)
    if (w.folders.some((f) => pathKey(f) === k)) w.folders = w.folders.filter((f) => pathKey(f) !== k)
    else w.folders.push(path)
    settings.changed()
  }

  noteStatus(path: string, status: FileStatus) {
    const k = pathKey(path)
    if (status === 'seen') delete this.unseen[k]
    else this.unseen[k] = status
  }

  /** Bumped on every file event, so views that summarise many files (the tasks panel) can refresh. */
  changeSeq = $state(0)

  onFileChanged(path: string, kind: 'created' | 'modified' | 'removed') {
    this.changeSeq++
    const k = pathKey(path)
    if (kind !== 'modified') {
      const parent = pathKey(dirName(path))
      this.dirVersion[parent] = (this.dirVersion[parent] ?? 0) + 1
    }
    if (kind === 'removed') delete this.unseen[k]
    else if (this.isWatched(path)) this.unseen[k] = kind === 'created' || this.unseen[k] === 'new' ? 'new' : 'changed'
  }

  markSeen(path: string) {
    delete this.unseen[pathKey(path)]
    return api.markSeen(path).catch(() => {})
  }

  /** Number of unseen files inside a folder, for the badge on collapsed folders. */
  unseenUnder(folder: string) {
    const f = pathKey(folder)
    return Object.keys(this.unseen).filter((k) => k.startsWith(f + '\\')).length
  }

  /** Watch folders and explorer roots recursively, and the folders of open tabs flat. */
  syncWatch(tabPaths: string[]) {
    const recursive = [...(settings.value?.watch.folders ?? []), ...this.roots]
    const flat = [...new Set(tabPaths.map(dirName))]
    api.updateWatch(recursive, flat).catch(() => {})
  }
}

export const workspace = new WorkspaceStore()
