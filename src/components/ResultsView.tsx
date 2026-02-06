import { CheckCircle, AlertCircle, Download } from 'lucide-react';

interface CompressionResult {
  file_path: string;
  filename: string;
  original_size: number;
  compressed_size: number;
  compression_ratio: number;
  success: boolean;
  error_message?: string;
  processing_time_ms: number;
}

interface ResultsViewProps {
  results: CompressionResult[];
}

export default function ResultsView({ results }: ResultsViewProps) {
  const formatFileSize = (bytes: number): string => {
    if (bytes === 0) return '0 Bytes';
    const k = 1024;
    const sizes = ['Bytes', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return Math.round((bytes / Math.pow(k, i)) * 100) / 100 + ' ' + sizes[i];
  };

  const successCount = results.filter((r) => r.success).length;
  const totalSaved = results.reduce(
    (sum, r) => sum + (r.original_size - r.compressed_size),
    0
  );

  if (results.length === 0) {
    return (
      <div className="text-center py-12">
        <Download className="w-12 h-12 text-slate-500 mx-auto mb-4" />
        <p className="text-slate-400">No results yet. Start a compression to see results.</p>
      </div>
    );
  }

  return (
    <div className="space-y-4">
      <div className="grid grid-cols-3 gap-4 mb-6">
        <div className="bg-emerald-900/30 border border-emerald-800/50 rounded-lg p-4">
          <p className="text-xs text-emerald-300 uppercase tracking-wide">Successful</p>
          <p className="text-3xl font-bold text-emerald-400 mt-1">{successCount}</p>
          <p className="text-xs text-emerald-300/60 mt-1">of {results.length} files</p>
        </div>
        <div className="bg-blue-900/30 border border-blue-800/50 rounded-lg p-4">
          <p className="text-xs text-blue-300 uppercase tracking-wide">Space Saved</p>
          <p className="text-3xl font-bold text-blue-400 mt-1">
            {(totalSaved / (1024 * 1024)).toFixed(2)} MB
          </p>
          <p className="text-xs text-blue-300/60 mt-1">
            {totalSaved > 0
              ? (
                  (totalSaved /
                    results.reduce((sum, r) => sum + r.original_size, 0)) *
                  100
                ).toFixed(1)
              : 0}
            % reduction
          </p>
        </div>
        <div className="bg-purple-900/30 border border-purple-800/50 rounded-lg p-4">
          <p className="text-xs text-purple-300 uppercase tracking-wide">Avg Time</p>
          <p className="text-3xl font-bold text-purple-400 mt-1">
            {(
              results.reduce((sum, r) => sum + r.processing_time_ms, 0) /
              results.length /
              1000
            ).toFixed(2)}{' '}
            s
          </p>
          <p className="text-xs text-purple-300/60 mt-1">per file</p>
        </div>
      </div>

      <div className="overflow-x-auto">
        <table className="w-full text-left text-sm">
          <thead className="border-b border-slate-700">
            <tr>
              <th className="px-4 py-3 text-slate-300 font-semibold">Status</th>
              <th className="px-4 py-3 text-slate-300 font-semibold">Filename</th>
              <th className="px-4 py-3 text-slate-300 font-semibold">Original</th>
              <th className="px-4 py-3 text-slate-300 font-semibold">Compressed</th>
              <th className="px-4 py-3 text-slate-300 font-semibold">Saved</th>
              <th className="px-4 py-3 text-slate-300 font-semibold">Time</th>
            </tr>
          </thead>
          <tbody>
            {results.map((result, index) => (
              <tr
                key={index}
                className="border-b border-slate-700/50 hover:bg-slate-700/30 transition"
              >
                <td className="px-4 py-3">
                  {result.success ? (
                    <CheckCircle className="w-5 h-5 text-emerald-400" />
                  ) : (
                    <AlertCircle className="w-5 h-5 text-red-400" />
                  )}
                </td>
                <td className="px-4 py-3 font-mono text-slate-200 truncate">
                  {result.filename}
                </td>
                <td className="px-4 py-3 text-slate-300">
                  {formatFileSize(result.original_size)}
                </td>
                <td className="px-4 py-3 text-slate-300">
                  {formatFileSize(result.compressed_size)}
                </td>
                <td className="px-4 py-3 text-emerald-400 font-semibold">
                  {result.success
                    ? `${result.compression_ratio.toFixed(1)}%`
                    : '-'}
                </td>
                <td className="px-4 py-3 text-slate-400">
                  {(result.processing_time_ms / 1000).toFixed(2)}s
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {results.some((r) => !r.success) && (
        <div className="bg-red-900/30 border border-red-800/50 rounded-lg p-4">
          <p className="text-sm text-red-300">
            <strong>Note:</strong> Some files failed to compress. Check error messages in the table.
          </p>
        </div>
      )}
    </div>
  );
}
