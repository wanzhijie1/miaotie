import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { Note } from '../types'

export const useNoteStore = defineStore('notes', () => {
  const notes = ref<Note[]>([])
  const loading = ref(false)

  async function fetchNotes() {
    loading.value = true
    try {
      notes.value = await invoke<Note[]>('get_all_notes')
    } catch (e) {
      console.error('Failed to fetch notes:', e)
    } finally {
      loading.value = false
    }
  }

  async function createNote(positionX?: number, positionY?: number) {
    try {
      const note = await invoke<Note>('create_note', {
        positionX,
        positionY,
      })
      notes.value.unshift(note)
      return note
    } catch (e) {
      console.error('Failed to create note:', e)
    }
  }

  async function updateNote(note: Note) {
    try {
      await invoke('update_note', { note })
      const idx = notes.value.findIndex((n) => n.id === note.id)
      if (idx !== -1) {
        notes.value[idx] = note
      }
    } catch (e) {
      console.error('Failed to update note:', e)
    }
  }

  async function deleteNote(id: string) {
    try {
      await invoke('delete_note', { id })
      notes.value = notes.value.filter((n) => n.id !== id)
    } catch (e) {
      console.error('Failed to delete note:', e)
    }
  }

  async function getNote(id: string): Promise<Note | null> {
    try {
      return await invoke<Note | null>('get_note', { id })
    } catch (e) {
      console.error('Failed to get note:', e)
      return null
    }
  }

  return { notes, loading, fetchNotes, createNote, updateNote, deleteNote, getNote }
})
