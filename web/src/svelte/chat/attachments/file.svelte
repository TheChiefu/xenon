<script lang="ts">
import download from "@assets/icons/download.svg?raw";
import { tick } from "svelte";
import { fetchFileBlob } from "@/lib/utils";

interface Props {
    id: string;
    spoiler?: boolean;
    filename: string;
    // The file's formatted size, shown next to the name
    size?: string;
}

let { id, spoiler, filename, size }: Props = $props();
let url = $state("");

// Fetches the file when the card is clicked, then downloads it through the anchor
function onAnchorClick(event: MouseEvent): void {
    if (url !== "") {
        return;
    }

    event.preventDefault();
    const anchor = event.currentTarget as HTMLAnchorElement;
    fetchFileBlob(id, spoiler).then(async (fetched) => {
        url = fetched.url;
        await tick();
        anchor.click();
    }).catch(console.warn);
}
</script>

<style>

    .file {
        display: flex;
        align-items: center;
        gap: var(--inline-gap);
        height: var(--file-height);
        width: var(--file-width);
        max-width: 100%;
        padding: 0 var(--control-padding);
        border: 1px solid var(--border);
    }

    .name {
        min-width: 0;
        overflow: hidden;
        white-space: nowrap;
        text-overflow: ellipsis;
        user-select: none;
    }

    .size {
        color: var(--text-dim);
        font-size: 0.85rem;
        user-select: none;
    }

</style>

<a
    class="file"
    href={url}
    download={filename}
    aria-label="Download attachment"
    title="Download Attachment"
    onclick={onAnchorClick}
>
    <span class="icon" aria-hidden="true">{@html download}</span>
    <span class="name">{filename}</span>
    {#if size !== undefined}<span class="size">{size}</span>{/if}
</a>
