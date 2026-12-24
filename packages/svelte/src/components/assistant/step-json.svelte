<script lang="ts">
    import { CodeBlock, CodeBlockContent, CodeBlockHeader, CodeBlockTitle } from '@/components/ui/code-block';

    let { title, value }: { title: string; value: string } = $props();
</script>

<CodeBlock size="sm">
    <CodeBlockHeader><CodeBlockTitle>{title}</CodeBlockTitle></CodeBlockHeader>
    <CodeBlockContent class="max-h-64" wrap aria-label={title} code={value} />
</CodeBlock>
