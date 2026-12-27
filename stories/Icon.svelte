<script lang="ts">
  // The icons stay in the apps; these few are only for the stories.
  const paths = {
    plus: 'M12 5v14M5 12h14',
    'eye-off': 'M3 3l18 18M10.6 5.1A10 10 0 0 1 12 5c6.5 0 10 7 10 7a17 17 0 0 1-3.2 4M6.6 6.6C3.8 8.4 2 12 2 12s3.5 7 10 7a9.6 9.6 0 0 0 5.4-1.6M9.9 9.9a3 3 0 0 0 4.2 4.2',
    through: 'M5 3l5.5 15 2.2-6.3L19 9.5zM14 14l5 5',
    edit: 'M4 20l1-4L16 5l3 3L8 19z',
  };
  type IconName = keyof typeof paths;
  let { name, size = 18 }: { name: IconName; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={paths[name]} /></svg>
