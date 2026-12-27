<script lang="ts">
  // The icons stay in the apps; these few are only for the stories.
  const paths = {
    menu: 'M4 6h16M4 12h16M4 18h16',
    back: 'm14 6-6 6 6 6',
    plus: 'M12 5v14M5 12h14',
    'eye-off': 'M3 3l18 18M10.6 5.1A10 10 0 0 1 12 5c6.5 0 10 7 10 7a17 17 0 0 1-3.2 4M6.6 6.6C3.8 8.4 2 12 2 12s3.5 7 10 7a9.6 9.6 0 0 0 5.4-1.6M9.9 9.9a3 3 0 0 0 4.2 4.2',
    through: 'M5 3l5.5 15 2.2-6.3L19 9.5zM14 14l5 5',
    edit: 'M4 20l1-4L16 5l3 3L8 19z',
    copy: 'M9 9h11v11H9zM5 15H4V4h11v1',
    trash: 'M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3',
    settings: 'M4 6h10M18 6h2M16 4v4M4 12h2M10 12h10M8 10v4M4 18h8M16 18h4M14 16v4',
    note: 'M5 4h14v10l-6 6H5zM19 14h-6v6',
    check: 'm5 12 5 5 9-10',
    pin: 'M9 4h6l-1 6 3 3H7l3-3-1-6zM12 13v7',
    camera: 'M4 7h4l2-3h4l2 3h4v12H4zM12 16a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7z',
    grid: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
    lock: 'M6 11h12v9H6zM8 11V8a4 4 0 0 1 8 0v3',
    star: 'M12 4l2.5 5.2 5.5.8-4 4 1 5.6-5-2.7-5 2.7 1-5.6-4-4 5.5-.8z',
  };
  type IconName = keyof typeof paths;
  let { name, size = 18 }: { name: IconName; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={paths[name]} /></svg>
