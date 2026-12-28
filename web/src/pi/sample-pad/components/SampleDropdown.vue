<script setup>
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'

import { basename } from '@shared/utils/helpers'
import SampleBrowser from './SampleBrowser.vue'

// Looks like a plain <select>; clicking it opens the sample browser in a popup with the search
// box focused, so you can start typing straight away. Choosing a file closes the popup.
const props = defineProps({
  files: { type: Array, required: true },
  modelValue: { type: String, default: '' },
})
const emit = defineEmits(['update:modelValue'])

const open = ref(false)
const root = ref(null)
const trigger = ref(null)
const browser = ref(null)

async function show() {
  open.value = true
  await nextTick()
  browser.value?.focus()
}

function hide({ refocus = false } = {}) {
  open.value = false
  if (refocus) trigger.value?.focus()
}

const toggle = () => (open.value ? hide() : show())

function choose(path) {
  emit('update:modelValue', path)
  hide({ refocus: true })
}

// Close when clicking anywhere outside the dropdown. Only listen while it's open.
function onDocumentPointer(e) {
  if (!root.value?.contains(e.target)) hide()
}
watch(open, (isOpen) => {
  if (isOpen) document.addEventListener('pointerdown', onDocumentPointer)
  else document.removeEventListener('pointerdown', onDocumentPointer)
})
onBeforeUnmount(() => document.removeEventListener('pointerdown', onDocumentPointer))
</script>

<template>
  <div ref="root" class="dropdown" @keydown.esc.stop="hide({ refocus: true })">
    <button
      ref="trigger"
      type="button"
      class="trigger"
      :class="{ open }"
      :disabled="!files.length"
      :title="modelValue"
      @click="toggle"
      @keydown.down.prevent="show"
    >
      <span class="label" :class="{ placeholder: !modelValue }">
        {{ !files.length ? 'No audio files found' : modelValue ? basename(modelValue) : 'Choose a sample…' }}
      </span>
      <span class="caret">▾</span>
    </button>

    <div v-show="open" class="popup">
      <SampleBrowser ref="browser" :files="files" :model-value="modelValue" @update:model-value="choose" />
    </div>
  </div>
</template>

<style scoped>
.dropdown {
  position: relative;
  flex: 1;
  min-width: 0;
}

/* Matches the plain <select> styling from base.css. */
.trigger {
  display: flex;
  align-items: center;
  gap: 6px;
  width: 100%;
  padding: 0 8px;
  text-align: left;
}

.trigger.open,
.trigger:focus-visible {
  outline: none;
  border-color: var(--accent);
}

.label {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.label.placeholder {
  color: var(--dim);
}

.caret {
  flex: none;
  color: var(--dim);
  font-size: 11px;
}

.popup {
  position: absolute;
  top: calc(100% + 4px);
  left: 0;
  right: 0;
  z-index: 10;
  padding: 6px;
  background: var(--card);
  border: 1px solid var(--line);
  border-radius: 6px;
  box-shadow: 0 6px 18px rgba(0, 0, 0, .45);
}
</style>
