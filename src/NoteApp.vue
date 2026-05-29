<script setup lang="ts">
import { ref, onMounted, onUnmounted, computed, watchEffect } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow, LogicalPosition, LogicalSize } from '@tauri-apps/api/window'
import type { Note } from './types'
import { NOTE_COLORS } from './types'

const note = ref<Note | null>(null)
const isEditingTitle = ref(false)
const showColorPicker = ref(false)
const showDeleteConfirm = ref(false)
const titleInputRef = ref<HTMLInputElement | null>(null)
const contentRef = ref<HTMLTextAreaElement | null>(null)

// Edge hide state
const EDGE_THRESHOLD = 10
const STRIP_WIDTH = 6
const ANIM_STEPS = 12
const ANIM_STEP_MS = 16

const isShrunk = ref(false)
let shrinkSide: 'left' | 'right' | 'top' | null = null
let savedPos = { x: 0, y: 0 }
let savedSize = { width: 0, height: 0 }
let mouseLeaveTimer: ReturnType<typeof setTimeout> | null = null
let positionSaveTimer: ReturnType<typeof setTimeout> | null = null
let isDragging = false
let animating = false

const bgColor = computed(() => {
  if (!note.value) return '#FFF9B1'
  return NOTE_COLORS[note.value.color]?.value || '#FFF9B1'
})

// Sync body background with note color to prevent transparent edges when shrunk
watchEffect(() => {
  document.body.style.backgroundColor = bgColor.value
  document.documentElement.style.backgroundColor = bgColor.value
})

const displayTitle = computed(() => {
  if (!note.value) return '秒贴便签'
  return note.value.title || '无标题'
})

let saveTimer: ReturnType<typeof setTimeout> | null = null

function onContentInput() {
  if (saveTimer) clearTimeout(saveTimer)
  saveTimer = setTimeout(() => saveNote(), 500)
}

function onTitleInput() {
  if (saveTimer) clearTimeout(saveTimer)
  saveTimer = setTimeout(() => saveNote(), 500)
}

function startEditTitle() {
  isEditingTitle.value = true
  setTimeout(() => titleInputRef.value?.focus(), 50)
}

function finishEditTitle() {
  isEditingTitle.value = false
  saveNote()
}

async function saveNote() {
  if (!note.value) return
  note.value.updated_at = new Date().toISOString()
  note.value.sync_status = 'pending'
  try {
    await invoke('update_note', { note: note.value })
  } catch (e) {
    console.error('Failed to save note:', e)
  }
}

async function changeColor(color: string) {
  if (!note.value) return
  note.value.color = color
  note.value.updated_at = new Date().toISOString()
  note.value.sync_status = 'pending'
  await invoke('update_note', { note: note.value })
  showColorPicker.value = false
}

async function togglePin() {
  if (!note.value) return
  note.value.is_pinned = !note.value.is_pinned
  note.value.updated_at = new Date().toISOString()
  note.value.sync_status = 'pending'
  try {
    await invoke('update_note', { note: note.value })
    const appWindow = getCurrentWindow()
    await appWindow.setAlwaysOnTop(note.value.is_pinned)
  } catch (e) {
    console.error('Failed to toggle pin:', e)
  }
}

async function deleteNote() {
  if (!note.value) return
  try {
    await invoke('delete_note', { id: note.value.id })
    const appWindow = getCurrentWindow()
    await appWindow.destroy()
  } catch (e) {
    console.error('Failed to delete note:', e)
  }
}

async function handleClose() {
  await saveNote()
  const appWindow = getCurrentWindow()
  await appWindow.hide()
}

function confirmDelete() {
  showDeleteConfirm.value = true
}

async function savePosition() {
  if (!note.value || isShrunk.value || animating) return
  try {
    const appWindow = getCurrentWindow()
    const pos = await appWindow.outerPosition()
    const size = await appWindow.outerSize()
    note.value.position_x = pos.x
    note.value.position_y = pos.y
    note.value.width = size.width
    note.value.height = size.height
    note.value.updated_at = new Date().toISOString()
    await invoke('update_note', { note: note.value })
  } catch (e) {
    console.error('Failed to save position:', e)
  }
}

function getScreenBounds() {
  return {
    width: window.screen.availWidth,
    height: window.screen.availHeight,
  }
}

async function animateWindow(
  startPos: { x: number; y: number },
  endPos: { x: number; y: number },
  startSize: { width: number; height: number },
  endSize: { width: number; height: number }
) {
  animating = true
  const appWindow = getCurrentWindow()
  for (let i = 1; i <= ANIM_STEPS; i++) {
    const t = easeOutCubic(i / ANIM_STEPS)
    const x = Math.round(startPos.x + (endPos.x - startPos.x) * t)
    const y = Math.round(startPos.y + (endPos.y - startPos.y) * t)
    const w = Math.round(startSize.width + (endSize.width - startSize.width) * t)
    const h = Math.round(startSize.height + (endSize.height - startSize.height) * t)
    await appWindow.setPosition(new LogicalPosition(x, y))
    await appWindow.setSize(new LogicalSize(w, h))
    await new Promise((r) => setTimeout(r, ANIM_STEP_MS))
  }
  animating = false
}

function easeOutCubic(t: number): number {
  return 1 - Math.pow(1 - t, 3)
}

async function checkEdgeAndShrink() {
  if (isShrunk.value || animating) return
  const appWindow = getCurrentWindow()
  const pos = await appWindow.outerPosition()
  const size = await appWindow.outerSize()
  const screen = getScreenBounds()

  shrinkSide = null

  if (pos.x <= EDGE_THRESHOLD) {
    shrinkSide = 'left'
  } else if (pos.x + size.width >= screen.width - EDGE_THRESHOLD) {
    shrinkSide = 'right'
  } else if (pos.y <= EDGE_THRESHOLD) {
    shrinkSide = 'top'
  }

  if (!shrinkSide) return

  savedPos = { x: pos.x, y: pos.y }
  savedSize = { width: size.width, height: size.height }
  isShrunk.value = true

  let endPos: { x: number; y: number }
  let endSize: { width: number; height: number }

  if (shrinkSide === 'left') {
    endPos = { x: pos.x, y: pos.y }
    endSize = { width: STRIP_WIDTH, height: size.height }
  } else if (shrinkSide === 'right') {
    endPos = { x: pos.x + size.width - STRIP_WIDTH, y: pos.y }
    endSize = { width: STRIP_WIDTH, height: size.height }
  } else {
    endPos = { x: pos.x, y: pos.y }
    endSize = { width: size.width, height: STRIP_WIDTH }
  }

  // Disable shadow before shrinking to avoid dark edge artifact
  await appWindow.setShadow(false)
  await animateWindow(
    { x: pos.x, y: pos.y }, endPos,
    { width: size.width, height: size.height }, endSize
  )
}

async function expandFromEdge() {
  if (!isShrunk.value || animating) return
  const appWindow = getCurrentWindow()
  const currentPos = await appWindow.outerPosition()
  const currentSize = await appWindow.outerSize()

  isShrunk.value = false
  shrinkSide = null

  await animateWindow(
    { x: currentPos.x, y: currentPos.y },
    { x: savedPos.x, y: savedPos.y },
    { width: currentSize.width, height: currentSize.height },
    { width: savedSize.width, height: savedSize.height }
  )
  // Re-enable shadow after expanding
  await appWindow.setShadow(true)
}

function onMouseEnter() {
  if (mouseLeaveTimer) {
    clearTimeout(mouseLeaveTimer)
    mouseLeaveTimer = null
  }
  expandFromEdge()
}

function onMouseLeave() {
  if (!isShrunk.value) {
    mouseLeaveTimer = setTimeout(() => {
      checkEdgeAndShrink()
    }, 600)
  }
}

function onDocumentMouseUp() {
  if (isDragging) {
    isDragging = false
    setTimeout(() => {
      checkEdgeAndShrink()
    }, 150)
  }
}

function onDragRegionMouseDown() {
  isDragging = true
}

onMounted(async () => {
  const params = new URLSearchParams(window.location.search)
  const noteId = params.get('id') || ''

  if (noteId) {
    try {
      note.value = await invoke<Note | null>('get_note', { id: noteId }) || null
      if (note.value?.content === '') {
        setTimeout(() => contentRef.value?.focus(), 200)
      }
    } catch (e) {
      console.error('Failed to load note:', e)
    }
  }

  const appWindow = getCurrentWindow()

  positionSaveTimer = setInterval(() => savePosition(), 3000)

  document.addEventListener('mouseup', onDocumentMouseUp)

  appWindow.onCloseRequested(async (event) => {
    event.preventDefault()
    await saveNote()
    await appWindow.hide()
  })
})

onUnmounted(() => {
  if (positionSaveTimer) clearInterval(positionSaveTimer)
  if (mouseLeaveTimer) clearTimeout(mouseLeaveTimer)
  document.removeEventListener('mouseup', onDocumentMouseUp)
})
</script>

<template>
  <div
    v-if="note"
    class="w-full h-screen flex flex-col select-none overflow-hidden relative"
    :style="{ backgroundColor: bgColor }"
    @mouseenter="onMouseEnter"
    @mouseleave="onMouseLeave"
  >
    <!-- Shrunk overlay: pure color cover -->
    <div
      v-if="isShrunk"
      class="absolute inset-0 z-40"
      :style="{ backgroundColor: bgColor }"
    />

    <!-- Title bar -->
    <div
      class="flex items-center justify-between px-3 py-1.5"
      :style="{ backgroundColor: 'rgba(0,0,0,0.04)' }"
      @dblclick.prevent.stop
    >
      <!-- Drag handle + Title -->
      <div
        class="flex-1 min-w-0 mr-2 flex items-center"
        data-tauri-drag-region
        @mousedown="onDragRegionMouseDown"
      >
        <input
          v-if="isEditingTitle"
          ref="titleInputRef"
          v-model="note.title"
          @input="onTitleInput"
          @blur="finishEditTitle"
          @keydown.enter="finishEditTitle"
          class="w-full text-sm font-semibold bg-transparent outline-none border-b border-gray-300 text-gray-700 placeholder-gray-400"
          placeholder="输入标题..."
          spellcheck="false"
        />
        <span
          v-else
          @dblclick.stop="startEditTitle"
          class="text-sm font-semibold text-gray-700 cursor-default truncate block"
          data-tauri-drag-region
        >
          {{ displayTitle }}
        </span>
      </div>

      <!-- Action buttons -->
      <div class="flex items-center gap-0.5">
        <button
          @click.stop="togglePin"
          class="p-1.5 rounded hover:bg-black/10 transition-colors"
          :title="note.is_pinned ? '取消置顶' : '置顶'"
        >
          <svg v-if="note.is_pinned" xmlns="http://www.w3.org/2000/svg" class="w-4 h-4 text-orange-500" viewBox="0 0 24 24" fill="currentColor">
            <path d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z"/>
          </svg>
          <svg v-else xmlns="http://www.w3.org/2000/svg" class="w-4 h-4 text-gray-400" viewBox="0 0 24 24" fill="currentColor">
            <path d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z"/>
          </svg>
        </button>
        <div class="relative">
          <button
            @click.stop="showColorPicker = !showColorPicker"
            class="p-1.5 rounded hover:bg-black/10 transition-colors"
            title="更换颜色"
          >
            <svg xmlns="http://www.w3.org/2000/svg" class="w-4 h-4 text-gray-500" viewBox="0 0 24 24" fill="currentColor">
              <path d="M12 22C6.49 22 2 17.51 2 12S6.49 2 12 2s10 4.04 10 9c0 3.31-2.69 6-6 6h-1.77c-.28 0-.5.22-.5.5 0 .12.05.23.13.33.41.47.64 1.06.64 1.67A2.5 2.5 0 0112 22zm0-18c-4.41 0-8 3.59-8 8s3.59 8 8 8c.28 0 .5-.22.5-.5a.54.54 0 00-.14-.35c-.41-.46-.63-1.05-.63-1.65a2.5 2.5 0 012.5-2.5H16c2.21 0 4-1.79 4-4 0-3.86-3.59-7-8-7z"/>
            </svg>
          </button>
          <div
            v-if="showColorPicker"
            class="absolute right-0 top-8 bg-white rounded-lg shadow-xl p-2 flex gap-1.5 z-50"
            @click.stop
          >
            <button
              v-for="(info, key) in NOTE_COLORS"
              :key="key"
              @click="changeColor(key)"
              class="w-6 h-6 rounded-full border-2 transition-transform hover:scale-110"
              :style="{ backgroundColor: info.value, borderColor: note.color === key ? '#333' : 'transparent' }"
              :title="info.name"
            />
          </div>
        </div>
        <button
          @click.stop="confirmDelete"
          class="p-1.5 rounded hover:bg-red-200 transition-colors"
          title="删除便签"
        >
          <svg xmlns="http://www.w3.org/2000/svg" class="w-4 h-4 text-gray-400 hover:text-red-500" viewBox="0 0 24 24" fill="currentColor">
            <path d="M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z"/>
          </svg>
        </button>
        <button
          @click.stop="handleClose"
          class="p-1.5 rounded hover:bg-black/10 transition-colors ml-0.5"
          title="隐藏便签"
        >
          <svg xmlns="http://www.w3.org/2000/svg" class="w-4 h-4 text-gray-500" viewBox="0 0 24 24" fill="currentColor">
            <path d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"/>
          </svg>
        </button>
      </div>
    </div>

    <!-- Content area -->
    <div class="flex-1 px-3 py-2 overflow-hidden">
      <textarea
        ref="contentRef"
        v-model="note.content"
        @input="onContentInput"
        class="note-content w-full h-full resize-none bg-transparent outline-none text-sm text-gray-800 placeholder-gray-400 leading-relaxed cursor-text"
        placeholder="在这里输入内容..."
        spellcheck="false"
      />
    </div>

    <!-- Delete confirmation -->
    <div
      v-if="showDeleteConfirm"
      class="absolute inset-0 bg-black/30 flex items-center justify-center z-50"
    >
      <div class="bg-white rounded-lg p-4 shadow-xl mx-4">
        <p class="text-sm text-gray-700 mb-3">确定要删除这个便签吗？</p>
        <div class="flex gap-2 justify-end">
          <button
            @click="showDeleteConfirm = false"
            class="px-3 py-1.5 text-xs rounded-md bg-gray-100 hover:bg-gray-200 text-gray-600 transition-colors"
          >
            取消
          </button>
          <button
            @click="deleteNote"
            class="px-3 py-1.5 text-xs rounded-md bg-red-500 hover:bg-red-600 text-white transition-colors"
          >
            删除
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
