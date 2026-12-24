<script lang="ts">
  import type { AutoLyricsConfig, AutoLyricsMode, AutoLyricsStatus } from "../../lib/autoLyricsApi";

  interface Props {
    status: AutoLyricsStatus;
    onSavePatch: (patch: Partial<AutoLyricsConfig>) => void;
  }

  let { status, onSavePatch }: Props = $props();
</script>

<div class="stg-section">
  <div class="stg-label"><span class="stg-label-dot" style="background:#f59e0b"></span>4. Perilaku Pindah Slide (State Machine)</div>
  <div class="stg-group">
    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Mode Operasi Default</div>
        <div class="stg-sub"><strong>Co-Pilot</strong> hanya menyorot prediksi slide berikutnya di layar operator; <strong>Auto</strong> langsung memindahkan slide.</div>
      </div>
      <div class="stg-ctrl">
        <select
          class="al-select"
          value={status.config.mode}
          onchange={(e) => onSavePatch({ mode: e.currentTarget.value as AutoLyricsMode, enabled: e.currentTarget.value !== "off" })}
        >
          <option value="off">Off</option>
          <option value="copilot">Co-Pilot (Sorot Prediksi)</option>
          <option value="auto">Auto (Pindah Otomatis)</option>
        </select>
      </div>
    </div>

    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Pre-emptive Trigger ({Math.round(status.config.preemptiveRatio * 100)}%)</div>
        <div class="stg-sub">Ambang kemiripan akhir baris slide aktif untuk memajukan slide lebih awal agar jemaat sempat membaca.</div>
      </div>
      <div class="stg-ctrl">
        <input
          type="range"
          min="0.55"
          max="0.88"
          step="0.02"
          value={status.config.preemptiveRatio}
          oninput={(e) => onSavePatch({ preemptiveRatio: Number(e.currentTarget.value) })}
        />
      </div>
    </div>

    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Ambang Lompat Bagian / Reff ({Math.round(status.config.jumpThreshold * 100)}%)</div>
        <div class="stg-sub">Skor ketat (butuh 2 deteksi berturut-turut) agar tahan improvisasi WL tapi tetap bisa menangkap lompat ke Chorus.</div>
      </div>
      <div class="stg-ctrl">
        <input
          type="range"
          min="0.70"
          max="0.94"
          step="0.02"
          value={status.config.jumpThreshold}
          oninput={(e) => onSavePatch({ jumpThreshold: Number(e.currentTarget.value) })}
        />
      </div>
    </div>

    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Cooldown Antar Pindah ({(status.config.cooldownMs / 1000).toFixed(1)} dtk)</div>
        <div class="stg-sub">Jeda kunci setelah pindah otomatis untuk mencegah double-jump. Klik manual operator selalu diprioritaskan.</div>
      </div>
      <div class="stg-ctrl">
        <input
          type="range"
          min="1000"
          max="3500"
          step="200"
          value={status.config.cooldownMs}
          oninput={(e) => onSavePatch({ cooldownMs: Number(e.currentTarget.value) })}
        />
      </div>
    </div>
  </div>
</div>
