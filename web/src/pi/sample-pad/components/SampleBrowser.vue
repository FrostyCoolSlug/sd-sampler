<script setup>
import { computed, nextTick, reactive, ref, watch } from 'vue'

// A searchable, collapsible tree of the files in the samples folder.
//
// `files` is the plugin's getSamples list: [{ value, label }], where value is the path relative
// to the samples folder, always '/'-separated. `v-model` is the selected file path, set by
// clicking a file (or Enter / Space on it). Keyboard: Enter in the search box chooses the first
// visible file, and the arrow keys move between the search box and the rows.
const props = defineProps({
  files: { type: Array, required: true },
  modelValue: { type: String, default: '' },
})
const emit = defineEmits(['update:modelValue'])

const query = ref('')
const search = ref(null)
const list = ref(null)

// Called by the dropdown when it opens. Selecting the old text means typing replaces it.
function focus() {
  search.value?.focus()
  search.value?.select()
}
defineExpose({ focus })

// Folders the user has opened while browsing, and the ones they've closed while searching
// (search results start fully expanded). The latter resets whenever the search changes.
const expanded = reactive(new Set())
const closedInSearch = reactive(new Set())
watch(query, () => closedInSearch.clear())

const terms = computed(() => query.value.toLowerCase().split(/\s+/).filter(Boolean))
const searching = computed(() => terms.value.length > 0)

// Every search word has to appear somewhere in the relative path, so a word can match a
// folder name ("drums") or the file name ("kick"), and "drums kick" narrows to both.
const matches = computed(() => {
  const paths = props.files.map((f) => f.value)
  if (!searching.value) return paths
  return paths.filter((p) => {
    const lower = p.toLowerCase()
    return terms.value.every((t) => lower.includes(t))
  })
})

function buildTree(paths) {
  const root = { folders: new Map(), files: [], count: 0 }
  for (const path of paths) {
    const parts = path.split('/')
    let node = root
    node.count++
    for (let i = 0; i < parts.length - 1; i++) {
      const name = parts[i]
      if (!node.folders.has(name)) {
        const folderPath = parts.slice(0, i + 1).join('/')
        node.folders.set(name, { name, path: folderPath, folders: new Map(), files: [], count: 0 })
      }
      node = node.folders.get(name)
      node.count++
    }
    node.files.push({ name: parts[parts.length - 1], path })
  }
  return root
}

const byName = (a, b) => a.name.localeCompare(b.name, undefined, { numeric: true, sensitivity: 'base' })

const isOpen = (path) => (searching.value ? !closedInSearch.has(path) : expanded.has(path))

// Flatten the visible part of the tree into rows (folders first, then files) with a depth
// for indentation. A flat list keeps the template simple and avoids a recursive component.
const rows = computed(() => {
  const out = []
  const walk = (node, depth) => {
    for (const folder of [...node.folders.values()].sort(byName)) {
      const open = isOpen(folder.path)
      out.push({ kind: 'folder', name: folder.name, path: folder.path, depth, open, count: folder.count })
      if (open) walk(folder, depth + 1)
    }
    for (const file of [...node.files].sort(byName)) {
      out.push({ kind: 'file', name: file.name, path: file.path, depth })
    }
  }
  walk(buildTree(matches.value), 0)
  return out
})

function toggle(path) {
  if (searching.value) {
    // Search results are open unless closed here.
    if (closedInSearch.has(path)) closedInSearch.delete(path)
    else closedInSearch.add(path)
  } else {
    if (expanded.has(path)) expanded.delete(path)
    else expanded.add(path)
  }
}

const select = (path) => emit('update:modelValue', path)

function selectFirstFile() {
  const first = rows.value.find((r) => r.kind === 'file')
  if (first) select(first.path)
}

// Focus a row if `el` is one, and report whether it was (false past either end of the list).
function focusRow(el) {
  if (!el?.classList.contains('item')) return false
  el.focus()
  return true
}

// Opening or closing a folder re-renders the rows, so look the row up again afterwards.
async function toggleKeepFocus(path) {
  toggle(path)
  await nextTick()
  list.value?.querySelector(`[data-path="${CSS.escape(path)}"]`)?.focus()
}
</script>

<template>
  <div class="browser">
    <input
      ref="search"
      v-model="query"
      type="text"
      placeholder="Search files and folders…"
      spellcheck="false"
      @keydown.enter.prevent="selectFirstFile"
      @keydown.down.prevent="focusRow(list?.firstElementChild)"
    >

    <div ref="list" class="list">
      <div
        v-for="row in rows"
        :key="row.kind + ':' + row.path"
        class="item"
        :class="[row.kind, { selected: row.kind === 'file' && row.path === modelValue }]"
        :style="{ paddingLeft: `${6 + row.depth * 14}px` }"
        :title="row.path"
        :data-path="row.path"
        tabindex="0"
        @click="row.kind === 'folder' ? toggle(row.path) : select(row.path)"
        @keydown.enter.prevent="row.kind === 'folder' ? toggleKeepFocus(row.path) : select(row.path)"
        @keydown.space.prevent="row.kind === 'folder' ? toggleKeepFocus(row.path) : select(row.path)"
        @keydown.down.prevent="focusRow($event.currentTarget.nextElementSibling)"
        @keydown.up.prevent="focusRow($event.currentTarget.previousElementSibling) || search.focus()"
      >
        <span class="icon">{{ row.kind === 'folder' ? (row.open ? '▾' : '▸') : '♪' }}</span>
        <span class="name">{{ row.name }}</span>
        <span v-if="row.kind === 'folder'" class="count">{{ row.count }}</span>
      </div>

      <div v-if="!rows.length" class="none">
        {{ searching ? 'Nothing matches your search' : 'No audio files found' }}
      </div>
    </div>
  </div>
</template>

<style scoped>
.browser {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.list {
  max-height: 220px;
  overflow-y: auto;
  padding: 3px 0;
  background: var(--field);
  border: 1px solid var(--line);
  border-radius: 5px;
}

.item {
  display: flex;
  align-items: center;
  gap: 6px;
  height: 24px;
  padding-right: 8px;
  cursor: pointer;
  user-select: none;
}

.item:hover {
  background: var(--card);
}

.item:focus-visible {
  outline: 1px solid var(--accent);
  outline-offset: -1px;
}

.item.selected {
  background: var(--accent);
  color: #fff;
}

.icon {
  width: 12px;
  flex: none;
  text-align: center;
  color: var(--dim);
  font-size: 11px;
}

.item.selected .icon {
  color: #fff;
}

.item.folder .name {
  font-weight: 600;
}

.name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.count {
  color: var(--dim);
  font-size: 11px;
  font-variant-numeric: tabular-nums;
}

.none {
  padding: 10px;
  text-align: center;
  color: var(--dim);
}
</style>
