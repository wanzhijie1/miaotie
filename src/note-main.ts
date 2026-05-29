import { createApp } from 'vue'
import { createPinia } from 'pinia'
import './style.css'
import NoteApp from './NoteApp.vue'

const pinia = createPinia()
const app = createApp(NoteApp)
app.use(pinia)
app.mount('#app')
