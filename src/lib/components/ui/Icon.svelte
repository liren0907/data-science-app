<script lang="ts">
    interface Props {
        name: string;
        size?: "xs" | "sm" | "md" | "lg" | number;
        color?: string;
        class?: string;
    }

    let { 
        name, 
        size = "md", 
        color = "currentColor", 
        class: className = "" 
    }: Props = $props();

    const sizeMap = {
        xs: "16px",
        sm: "20px",
        md: "24px",
        lg: "32px"
    };

    const computedSize = $derived(typeof size === "number" ? `${size}px` : (sizeMap[size] || sizeMap.md));
</script>

<span 
    class="material-symbols-outlined select-none {className}"
    style="font-size: {computedSize}; color: {color}; font-variation-settings: 'FILL' 0, 'wght' 500, 'GRAD' 0, 'opsz' 24;"
    aria-hidden="true"
>
    {name}
</span>
