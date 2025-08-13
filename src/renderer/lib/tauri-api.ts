// Tauri API wrapper to replace Electron IPC
import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import { readFile, writeFile, readDir, exists, createDir, removeFile, renameFile } from '@tauri-apps/plugin-fs';
import { homeDir, join } from '@tauri-apps/api/path';
import { Store } from '@tauri-apps/plugin-store';
import { open as shellOpen } from '@tauri-apps/plugin-shell';
import { platform } from '@tauri-apps/plugin-os';

// Create a store instance for settings
const store = new Store('settings.json');

// File operations
export const fileAPI = {
  async getFiles(directory: string) {
    return invoke('get_files', { directory });
  },
  
  async getFile(filePath: string) {
    return invoke('get_file', { filePath });
  },
  
  async saveFile(filePath: string, content: string) {
    return invoke('save_file', { filePath, content });
  },
  
  async openFile(filePath: string) {
    return invoke('open_file', { filePath });
  },
  
  async deleteFile(filePath: string) {
    return invoke('delete_file', { filePath });
  },
  
  async renameFile(oldPath: string, newPath: string) {
    return invoke('rename_file', { oldPath, newPath });
  },
  
  async getHomeDir() {
    return invoke('get_home_dir');
  },
  
  async ensurePilesDirectory() {
    return invoke('ensure_piles_directory');
  },
  
  async openDialog(options?: any) {
    return open(options);
  },
  
  async saveDialog(options?: any) {
    return save(options);
  },
};

// Index operations
export const indexAPI = {
  async load(indexPath: string) {
    return invoke('index_load', { indexPath });
  },
  
  async search(query: string, limit?: number) {
    return invoke('index_search', { query, limit });
  },
  
  async vectorSearch(query: string, embeddings: number[], limit?: number) {
    return invoke('index_vector_search', { query, embeddings, limit });
  },
  
  async update(filePath: string, content: string, metadata: any) {
    return invoke('index_update', { filePath, content, metadata });
  },
  
  async rebuild(directory: string) {
    return invoke('index_rebuild', { directory });
  },
};

// Store operations
export const storeAPI = {
  async get(key: string) {
    return invoke('store_get', { key });
  },
  
  async set(key: string, value: any) {
    return invoke('store_set', { key, value });
  },
  
  async delete(key: string) {
    return invoke('store_delete', { key });
  },
  
  async clear() {
    return invoke('store_clear');
  },
};

// AI operations
export const aiAPI = {
  async getKey(provider: string) {
    return invoke('get_ai_key', { provider });
  },
  
  async setKey(provider: string, apiKey: string) {
    return invoke('set_ai_key', { provider, apiKey });
  },
  
  async chat(provider: string, messages: any[], model?: string) {
    return invoke('ai_chat', { provider, messages, model });
  },
  
  async embed(provider: string, text: string, model?: string) {
    return invoke('ai_embed', { provider, text, model });
  },
};

// Utility operations
export const utilsAPI = {
  async parseFrontmatter(text: string) {
    return invoke('parse_frontmatter', { text });
  },
  
  async stringifyFrontmatter(content: string, data: any) {
    return invoke('stringify_frontmatter', { content, data });
  },
  
  async getPlatform() {
    return invoke('get_platform');
  },
  
  async openFolder(path: string) {
    return invoke('open_folder', { path });
  },
  
  async getAppVersion() {
    return invoke('get_app_version');
  },
};

// Platform detection
export const platformAPI = {
  async isMac() {
    const p = await platform();
    return p === 'darwin';
  },
  
  async isWindows() {
    const p = await platform();
    return p === 'windows';
  },
  
  async isLinux() {
    const p = await platform();
    return p === 'linux';
  },
  
  async isMobile() {
    const p = await platform();
    return p === 'ios' || p === 'android';
  },
  
  async isIOS() {
    const p = await platform();
    return p === 'ios';
  },
  
  async isAndroid() {
    const p = await platform();
    return p === 'android';
  },
};

// Export a unified API object that mimics the Electron preload API
export const tauriAPI = {
  file: fileAPI,
  index: indexAPI,
  store: storeAPI,
  ai: aiAPI,
  utils: utilsAPI,
  platform: platformAPI,
  
  // Direct passthrough for shell operations
  shell: {
    openPath: shellOpen,
  },
};

// For backward compatibility with Electron code
if (typeof window !== 'undefined') {
  (window as any).electron = tauriAPI;
  (window as any).api = tauriAPI;
}