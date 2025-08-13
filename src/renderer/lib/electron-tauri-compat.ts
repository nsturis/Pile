// Electron to Tauri compatibility layer
// This module provides a bridge between the existing Electron API calls and Tauri

import { fileAPI, indexAPI, storeAPI, aiAPI, utilsAPI, platformAPI, tauriAPI } from './tauri-api';

// Detect if we're running in Tauri or Electron
const isTauri = typeof window !== 'undefined' && window.__TAURI__ !== undefined;
const isElectron = typeof window !== 'undefined' && window.electron !== undefined;

// Create a unified API that works with both Electron and Tauri
export const createCompatAPI = () => {
  if (isTauri) {
    // Running in Tauri - use Tauri APIs
    return {
      // File operations
      getFiles: fileAPI.getFiles,
      getFile: fileAPI.getFile,
      saveFile: fileAPI.saveFile,
      openFile: fileAPI.openFile,
      deleteFile: fileAPI.deleteFile,
      renameFile: fileAPI.renameFile,
      openFileDialog: fileAPI.openDialog,
      saveFileDialog: fileAPI.saveDialog,
      
      // Store operations
      storeGet: storeAPI.get,
      storeSet: storeAPI.set,
      storeDelete: storeAPI.delete,
      storeClear: storeAPI.clear,
      
      // AI operations
      getAIKey: aiAPI.getKey,
      setAIKey: aiAPI.setKey,
      aiChat: aiAPI.chat,
      aiEmbed: aiAPI.embed,
      
      // Index operations
      indexLoad: indexAPI.load,
      indexSearch: indexAPI.search,
      indexVectorSearch: indexAPI.vectorSearch,
      indexUpdate: indexAPI.update,
      indexRebuild: indexAPI.rebuild,
      
      // Utility operations
      parseFrontmatter: utilsAPI.parseFrontmatter,
      stringifyFrontmatter: utilsAPI.stringifyFrontmatter,
      getPlatform: utilsAPI.getPlatform,
      openFolder: utilsAPI.openFolder,
      getAppVersion: utilsAPI.getAppVersion,
      
      // Platform detection
      isMac: platformAPI.isMac,
      isWindows: platformAPI.isWindows,
      isLinux: platformAPI.isLinux,
      isMobile: platformAPI.isMobile,
      isIOS: platformAPI.isIOS,
      isAndroid: platformAPI.isAndroid,
    };
  } else if (isElectron) {
    // Running in Electron - use existing Electron APIs
    const electronAPI = window.electron;
    return {
      // Map Electron API to unified interface
      getFiles: (directory: string) => electronAPI.getFiles(directory),
      getFile: (filePath: string) => electronAPI.getFile(filePath),
      saveFile: (filePath: string, content: string) => electronAPI.saveFile(filePath, content),
      openFile: (filePath: string) => electronAPI.openFile(filePath),
      deleteFile: (filePath: string) => electronAPI.deleteFile(filePath),
      renameFile: (oldPath: string, newPath: string) => electronAPI.renameFile(oldPath, newPath),
      openFileDialog: (options: any) => electronAPI.openFileDialog(options),
      saveFileDialog: (options: any) => electronAPI.saveFileDialog(options),
      
      // Store operations
      storeGet: (key: string) => electronAPI['electron-store-get'](key),
      storeSet: (key: string, value: any) => electronAPI['electron-store-set'](key, value),
      storeDelete: (key: string) => electronAPI['electron-store-delete'](key),
      storeClear: () => electronAPI['electron-store-clear'](),
      
      // AI operations
      getAIKey: (provider: string) => electronAPI['get-ai-key'](provider),
      setAIKey: (provider: string, key: string) => electronAPI['set-ai-key'](provider, key),
      aiChat: (provider: string, messages: any[], model?: string) => 
        electronAPI['ai-chat'](provider, messages, model),
      aiEmbed: (provider: string, text: string, model?: string) => 
        electronAPI['ai-embed'](provider, text, model),
      
      // Index operations
      indexLoad: (indexPath: string) => electronAPI['index-load'](indexPath),
      indexSearch: (query: string, limit?: number) => 
        electronAPI['index-search'](query, limit),
      indexVectorSearch: (query: string, embeddings: number[], limit?: number) => 
        electronAPI['index-vector-search'](query, embeddings, limit),
      indexUpdate: (filePath: string, content: string, metadata: any) => 
        electronAPI['index-update'](filePath, content, metadata),
      indexRebuild: (directory: string) => electronAPI['index-rebuild'](directory),
      
      // Utility operations
      parseFrontmatter: (text: string) => electronAPI['matter-parse'](text),
      stringifyFrontmatter: (content: string, data: any) => 
        electronAPI['matter-stringify'](content, data),
      getPlatform: () => electronAPI.getPlatform(),
      openFolder: (path: string) => electronAPI.openFolder(path),
      getAppVersion: () => electronAPI.getAppVersion(),
      
      // Platform detection
      isMac: () => electronAPI.isMac,
      isWindows: () => electronAPI.isWindows,
      isLinux: () => electronAPI.isLinux,
      isMobile: () => false, // Electron doesn't support mobile
      isIOS: () => false,
      isAndroid: () => false,
    };
  } else {
    // Running in browser/development - provide mock APIs
    console.warn('Running without Electron or Tauri - using mock APIs');
    return createMockAPI();
  }
};

// Mock API for development/testing
const createMockAPI = () => ({
  getFiles: async () => [],
  getFile: async () => ({ path: '', name: '', content: '', modified: 0, created: 0, size: 0 }),
  saveFile: async () => {},
  openFile: async () => '',
  deleteFile: async () => {},
  renameFile: async () => {},
  openFileDialog: async () => null,
  saveFileDialog: async () => null,
  
  storeGet: async () => null,
  storeSet: async () => {},
  storeDelete: async () => {},
  storeClear: async () => {},
  
  getAIKey: async () => null,
  setAIKey: async () => {},
  aiChat: async () => ({ message: '', usage: null }),
  aiEmbed: async () => ({ embeddings: [] }),
  
  indexLoad: async () => ({ total_documents: 0, last_updated: 0 }),
  indexSearch: async () => [],
  indexVectorSearch: async () => [],
  indexUpdate: async () => {},
  indexRebuild: async () => ({ total_documents: 0, last_updated: 0 }),
  
  parseFrontmatter: async () => ({ content: '', data: {}, excerpt: null }),
  stringifyFrontmatter: async () => '',
  getPlatform: async () => 'web',
  openFolder: async () => {},
  getAppVersion: async () => '0.0.0',
  
  isMac: async () => false,
  isWindows: async () => false,
  isLinux: async () => false,
  isMobile: async () => false,
  isIOS: async () => false,
  isAndroid: async () => false,
});

// Export the unified API
export const compatAPI = createCompatAPI();

// Also export platform detection utilities
export const platform = {
  isTauri,
  isElectron,
  isBrowser: !isTauri && !isElectron,
};

// Export window type augmentation for TypeScript
declare global {
  interface Window {
    __TAURI__?: any;
    electron?: any;
    api?: any;
  }
}