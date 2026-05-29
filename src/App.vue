<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { WebviewWindow } from '@tauri-apps/api/webviewWindow'
import { useNoteStore } from './stores/noteStore'

const store = useNoteStore()
const unlistenFns: (() => void)[] = []

onMounted(async () => {
  await store.fetchNotes()

  const ul1 = await listen('create-note', async () => {
    await handleCreate()
  })
  unlistenFns.push(ul1)

  const ul2 = await listen('note-updated', async () => {
    await store.fetchNotes()
  })
  unlistenFns.push(ul2)

  const ul3 = await listen('note-deleted', async () => {
    await store.fetchNotes()
  })
  unlistenFns.push(ul3)
})

onUnmounted(() => {
  unlistenFns.forEach((fn) => fn())
})

async function handleCreate() {
  try {
    const note = await store.createNote()
    if (note) {
      await openNoteWindow(note.id, note.title || '新便签', note.position_x, note.position_y, note.width, note.height, note.is_pinned)
    }
  } catch (e) {
    console.error('Failed to create note:', e)
  }
}

async function openNoteWindow(noteId: string, title: string, x: number, y: number, w: number, h: number, pinned: boolean) {
  const label = `note-${noteId}`
  const existing = await WebviewWindow.getByLabel(label)
  if (existing) {
    await existing.show()
    await existing.unminimize()
    await existing.setFocus()
    return
  }

  const webviewWindow = new WebviewWindow(label, {
    url: `/note.html?id=${noteId}`,
    title: title || '秒贴便签',
    width: w,
    height: h,
    x: x,
    y: y,
    alwaysOnTop: pinned,
    resizable: true,
    decorations: false,
    center: false,
    transparent: false,
  })

  webviewWindow.once('tauri://created', () => {
    console.log('Note window created:', label)
  })

  webviewWindow.once('tauri://error', (e) => {
    console.error('Note window error:', e)
  })
}

async function openExistingNote(noteId: string) {
  const note = store.notes.find((n) => n.id === noteId)
  if (note) {
    await openNoteWindow(note.id, note.title || '新便签', note.position_x, note.position_y, note.width, note.height, note.is_pinned)
  }
}

function formatDate(dateStr: string) {
  if (!dateStr) return ''
  const d = new Date(dateStr)
  return d.toLocaleDateString('zh-CN', { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' })
}
</script>

<template>
  <div class="w-full h-screen bg-gray-100 flex flex-col">
    <!-- Toolbar -->
    <div class="flex items-center justify-between px-4 py-3 bg-white border-b border-gray-200 shadow-sm" data-tauri-drag-region @dblclick.prevent.stop>
      <div class="flex items-center gap-2" data-tauri-drag-region>
        <svg xmlns="http://www.w3.org/2000/svg" class="w-5 h-5 text-amber-500" viewBox="0 0 24 24" fill="currentColor">
          <path d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z"/>
        </svg>
        <span class="text-sm font-semibold text-gray-700" data-tauri-drag-region>秒贴</span>
        <span class="text-xs text-gray-400 ml-1">{{ store.notes.length }} 个便签</span>
      </div>
      <button
        @click="handleCreate"
        class="flex items-center gap-1 px-3 py-1.5 text-xs font-medium text-white bg-amber-500 hover:bg-amber-600 rounded-md transition-colors"
      >
        <svg xmlns="http://www.w3.org/2000/svg" class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="currentColor">
          <path d="M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6v2z"/>
        </svg>
        新建便签
      </button>
    </div>

    <!-- Notes list -->
    <div class="flex-1 overflow-y-auto p-4">
      <div v-if="store.loading" class="flex items-center justify-center h-full">
        <span class="text-sm text-gray-400">加载中...</span>
      </div>
      <div v-else-if="store.notes.length === 0" class="flex flex-col items-center justify-center h-full gap-3">
        <svg xmlns="http://www.w3.org/2000/svg" class="w-16 h-16 text-gray-200" viewBox="0 0 24 24" fill="currentColor">
          <path d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z"/>
        </svg>
        <p class="text-sm text-gray-400">还没有便签</p>
        <button @click="handleCreate" class="text-xs text-amber-500 hover:text-amber-600 transition-colors">点击创建第一个便签</button>
      </div>
      <div v-else class="space-y-2">
        <div
          v-for="note in store.notes"
          :key="note.id"
          @click="openExistingNote(note.id)"
          class="flex items-center gap-3 p-3 bg-white rounded-lg shadow-sm hover:shadow-md transition-shadow cursor-pointer border border-gray-100 hover:border-amber-200"
        >
          <div
            class="w-3 h-8 rounded-full flex-shrink-0"
            :style="{ backgroundColor: note.color === 'white' ? '#e5e7eb' : ({yellow:'#FFF9B1',green:'#D3F9D8',blue:'#C5E1F5',pink:'#FFD6E0',purple:'#E8DAEF'}[note.color] || '#FFF9B1') }"
          />
          <div class="flex-1 min-w-0">
            <div class="flex items-center gap-1.5">
              <span class="text-sm font-medium text-gray-800 truncate">{{ note.title || '无标题' }}</span>
              <svg v-if="note.is_pinned" xmlns="http://www.w3.org/2000/svg" class="w-3 h-3 text-orange-400 flex-shrink-0" viewBox="0 0 24 24" fill="currentColor">
                <path d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z"/>
              </svg>
            </div>
            <p class="text-xs text-gray-400 truncate mt-0.5">{{ note.content || '空便签' }}</p>
          </div>
          <span class="text-[10px] text-gray-300 flex-shrink-0">{{ formatDate(note.updated_at) }}</span>
        </div>
      </div>
    </div>
  </div>
</template>
