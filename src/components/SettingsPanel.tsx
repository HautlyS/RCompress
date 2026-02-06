interface SettingsPanelProps {
  quality: number;
  setQuality: (value: number) => void;
  targetFormat: string;
  setTargetFormat: (value: string) => void;
  overwriteOriginal: boolean;
  setOverwriteOriginal: (value: boolean) => void;
}

export default function SettingsPanel({
  quality,
  setQuality,
  targetFormat,
  setTargetFormat,
  overwriteOriginal,
  setOverwriteOriginal,
}: SettingsPanelProps) {
  const presets = [
    { name: 'Web Rápida', quality: 60, format: 'webp' },
    { name: 'Balanceado', quality: 80, format: 'webp' },
    { name: 'Qualidade Máxima', quality: 95, format: 'avif' },
    { name: 'Tamanho Mínimo', quality: 40, format: 'webp' },
  ];

  return (
    <div className="space-y-6">
      <div>
        <h3 className="font-bold text-lg mb-4">Compression Presets</h3>
        <div className="grid grid-cols-2 gap-3">
          {presets.map((preset) => (
            <button
              key={preset.name}
              onClick={() => {
                setQuality(preset.quality);
                setTargetFormat(preset.format);
              }}
              className="p-3 rounded-lg bg-slate-700/50 hover:bg-slate-600/50 border border-slate-600/50 hover:border-blue-500 transition text-left"
            >
              <p className="font-semibold text-sm">{preset.name}</p>
              <p className="text-xs text-slate-400 mt-1">
                {preset.quality}% • {preset.format.toUpperCase()}
              </p>
            </button>
          ))}
        </div>
      </div>

      <div className="border-t border-slate-700 pt-6">
        <div className="space-y-4">
          <div>
            <div className="flex justify-between items-center mb-2">
              <label className="text-sm font-semibold text-slate-300">
                Quality
              </label>
              <span className="text-lg font-bold text-blue-400">{quality}%</span>
            </div>
            <input
              type="range"
              min="1"
              max="100"
              value={quality}
              onChange={(e) => setQuality(Number(e.target.value))}
              className="w-full h-2 bg-slate-700 rounded-lg appearance-none cursor-pointer accent-blue-500"
            />
            <div className="flex justify-between text-xs text-slate-400 mt-1">
              <span>Low</span>
              <span>High</span>
            </div>
          </div>

          <div>
            <label className="text-sm font-semibold text-slate-300 block mb-3">
              Target Format
            </label>
            <div className="grid grid-cols-3 gap-2">
              {['webp', 'avif', 'jpeg'].map((format) => (
                <button
                  key={format}
                  onClick={() => setTargetFormat(format)}
                  className={`py-2 px-3 rounded-lg font-semibold text-sm transition ${
                    targetFormat === format
                      ? 'bg-blue-600 text-white border border-blue-500'
                      : 'bg-slate-700/50 text-slate-300 border border-slate-600/50 hover:border-blue-500'
                  }`}
                >
                  {format.toUpperCase()}
                </button>
              ))}
            </div>
          </div>

          <div className="space-y-3 pt-4">
            <label className="flex items-center gap-3 cursor-pointer">
              <input
                type="checkbox"
                checked={overwriteOriginal}
                onChange={(e) => setOverwriteOriginal(e.target.checked)}
                className="w-5 h-5 rounded-lg bg-slate-700 border-slate-600 cursor-pointer"
              />
              <span className="text-sm font-semibold text-slate-300">
                Overwrite Original Files
              </span>
            </label>
            <p className="text-xs text-slate-400 ml-8">
              {overwriteOriginal
                ? 'Original files will be replaced with compressed versions'
                : 'Compressed files will be saved as new files'}
            </p>
          </div>
        </div>
      </div>

      <div className="bg-blue-900/30 border border-blue-800/50 rounded-lg p-4">
        <p className="text-sm text-blue-300">
          💡 <strong>Tip:</strong> Start with "Balanceado" preset for best results. Adjust quality based on your needs.
        </p>
      </div>
    </div>
  );
}
