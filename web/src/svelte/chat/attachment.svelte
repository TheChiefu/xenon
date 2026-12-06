<script lang="ts">
import { onDestroy } from "svelte";
import type { AttachmentInfo } from "@/bindings/types/messages";
import type { ActionReturn } from "svelte/action";
import { fetchFileBlob, formatBytes, type FetchedFile } from "@/lib/utils";
import Image from "./attachments/image.svelte";
import Video from "./attachments/video.svelte";
import Audio from "./attachments/audio.svelte";
import File from "./attachments/file.svelte";
import Pending from "./attachments/pending.svelte";

interface Props {
    attachment: AttachmentInfo;
}

let { attachment }: Props = $props();
let revealed = $state(false);
let file: FetchedFile | null = $state(null);
let failed = $state(false);
const size = $derived(attachment.byte_size);
const isMedia = $derived(
    attachment.mime.startsWith("image/") ||
    attachment.mime.startsWith("video/")
);

let removed = false;

// Fetches the file's bytes, for images shown inline
function load(): void {
    fetchFileBlob(attachment.id, attachment.spoiler).then((fetched) => {

        // Revoke a URL fetched after the attachment was removed
        if (removed) {
            URL.revokeObjectURL(fetched.url);
            return;
        }

        file = fetched;
    }).catch(() => {
        failed = true;
    });
}

// Only images are fetched in view, other files are downloaded on click
function lazyLoad(node: HTMLElement): ActionReturn {
    if (!isMedia || attachment.spoiler) {
        return {};
    }

    const observer = new IntersectionObserver((entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
            observer.disconnect();
            load();
        }
    });

    observer.observe(node);

    return {
        destroy() {
            observer.disconnect();
        },
    };
}

// Reveals a spoiler, fetching the file when it is an image
function reveal(): void {
    revealed = true;
    if (isMedia) {
        load();
    }
}

// Revokes the file's URL once the attachment is removed
onDestroy(() => {
    removed = true;

    if (file !== null) {
        URL.revokeObjectURL(file.url);
    }
});

</script>

<div class="attachment" use:lazyLoad>

    {#if attachment.spoiler && !revealed}
        <button onclick={reveal}>Spoiler ({attachment.mime} - {size})</button>
    {:else if isMedia}
        {#if file === null}
            <Pending filename={attachment.filename} media={true} {failed}/>
        {:else if attachment.mime.startsWith("image/")}
            <Image url={file.url} filename={attachment.filename}/>
        {:else if attachment.mime.startsWith("video/")}
            <Video url={file.url} filename={attachment.filename}/>
        {/if}
    {:else}
        <File id={attachment.id} spoiler={attachment.spoiler}
            filename={attachment.filename} size={formatBytes(attachment.byte_size)}/>
    {/if}

</div>
