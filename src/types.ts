export interface Note {
  id: string
  title: string
  content: string
  color: string
  position_x: number
  position_y: number
  width: number
  height: number
  is_pinned: boolean
  is_minimized: boolean
  created_at: string
  updated_at: string
  sync_status: 'synced' | 'pending' | 'conflict'
  deleted: boolean
}

export const NOTE_COLORS: Record<string, { name: string; value: string }> = {
  yellow: { name: '淡黄', value: '#FFF9B1' },
  green: { name: '淡绿', value: '#D3F9D8' },
  blue: { name: '淡蓝', value: '#C5E1F5' },
  pink: { name: '淡粉', value: '#FFD6E0' },
  purple: { name: '淡紫', value: '#E8DAEF' },
  white: { name: '白色', value: '#FFFFFF' },
}
