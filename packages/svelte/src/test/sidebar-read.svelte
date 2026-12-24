<script lang="ts">
    import { useSidebar } from '@/components/ui/sidebar';

    const sidebar = useSidebar();
</script>

<output>{sidebar.state} {sidebar.openMobile}</output>
