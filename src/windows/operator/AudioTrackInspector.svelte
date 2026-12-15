<script lang="ts">
  import type { AudioTrackMeta, MediaAsset } from "../../lib/types";
  import MediaInspectorModal from "./MediaInspectorModal.svelte";

  interface Props {
    asset: MediaAsset;
    meta: AudioTrackMeta;
    activeCurrentTime: number;
    isCurrentTrack: boolean;
    onSeekPreview: (sec: number) => void;
    onSave: (meta: AudioTrackMeta) => void;
    onClose: () => void;
  }

  let { asset, meta, activeCurrentTime, isCurrentTrack, onSeekPreview, onSave, onClose }: Props = $props();
</script>

<MediaInspectorModal
  {asset}
  {meta}
  {activeCurrentTime}
  isCurrentAudioTrack={isCurrentTrack}
  onSeekAudioPreview={onSeekPreview}
  {onSave}
  {onClose}
/>
