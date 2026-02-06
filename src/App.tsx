import { useState } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import CompressorInterface from './components/CompressorInterface';

function App() {
  const [selectedFolder, setSelectedFolder] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(false);

  const handleSelectFolder = async () => {
    try {
      const selected: string = await invoke('select_folder');
      if (selected) {
        setSelectedFolder(selected);
      }
    } catch (error) {
      console.error('Error selecting folder:', error);
    }
  };

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-900 via-slate-800 to-slate-900">
      <CompressorInterface
        selectedFolder={selectedFolder}
        onSelectFolder={handleSelectFolder}
        isLoading={isLoading}
        setIsLoading={setIsLoading}
      />
    </div>
  );
}

export default App;
