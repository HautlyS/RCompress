import { FileImage, Video, HardDrive } from 'lucide-react';

interface MediaFile {
  path: string;
  filename: string;
  file_type: string;
  size_bytes: number;
}

interface FileListViewProps {
  files: MediaFile[];
}

export default function FileListView({ files }: FileListViewProps) {
  const formatFileSize = (bytes: number): string => {
    if (bytes === 0) return '0 Bytes';
    const k = 1024;
    const sizes = ['Bytes', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return Math.round((bytes / Math.pow(k, i)) * 100) / 100 + ' ' + sizes[i];
  };

  const isImage = (filename: string): boolean => {
    const imageExts = ['jpg', 'jpeg', 'png', 'webp', 'avif', 'gif'];
    const ext = filename.split('.').pop()?.toLowerCase() || '';
    return imageExts.includes(ext);
  };

  if (files.length === 0) {
    return (
      <div className="text-center py-12">
        <FileImage className="w-12 h-12 text-slate-500 mx-auto mb-4" />
        <p className="text-slate-400">No media files found. Scan a folder to get started.</p>
      </div>
    );
  }

  return (
    <div className="overflow-x-auto">
      <table className="w-full text-left text-sm">
        <thead className="border-b border-slate-700">
          <tr>
            <th className="px-4 py-3 text-slate-300 font-semibold">Type</th>
            <th className="px-4 py-3 text-slate-300 font-semibold">Filename</th>
            <th className="px-4 py-3 text-slate-300 font-semibold">Size</th>
            <th className="px-4 py-3 text-slate-300 font-semibold">Path</th>
          </tr>
        </thead>
        <tbody>
          {files.map((file, index) => (
            <tr
              key={index}
              className="border-b border-slate-700/50 hover:bg-slate-700/30 transition"
            >
              <td className="px-4 py-3">
                {isImage(file.filename) ? (
                  <FileImage className="w-4 h-4 text-blue-400" />
                ) : (
                  <Video className="w-4 h-4 text-purple-400" />
                )}
              </td>
              <td className="px-4 py-3 font-mono text-slate-200">
                {file.filename}
              </td>
              <td className="px-4 py-3 text-slate-300">
                {formatFileSize(file.size_bytes)}
              </td>
              <td className="px-4 py-3 text-slate-400 truncate text-xs">
                {file.path}
              </td>
            </tr>
          ))}
        </tbody>
      </table>

      <div className="mt-4 p-4 bg-slate-700/30 rounded-lg">
        <div className="flex items-center gap-2 text-slate-300">
          <HardDrive className="w-4 h-4" />
          <span>
            Total: {files.length} files ({' '}
            {(
              files.reduce((sum, f) => sum + f.size_bytes, 0) /
              (1024 * 1024)
            ).toFixed(2)}{' '}
            MB)
          </span>
        </div>
      </div>
    </div>
  );
}
