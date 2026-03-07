<script lang="ts">
    import { type HTMLButtonAttributes } from "svelte/elements";

    interface Props extends HTMLButtonAttributes {
        variant?: "primary" | "secondary" | "accent" | "ghost" | "link" | "outline" | "error" | "warning" | "success" | "info";
        size?: "xs" | "sm" | "md" | "lg";
        loading?: boolean;
        circle?: boolean;
        square?: boolean;
        block?: boolean;
        active?: boolean;
    }

    let {
        variant = "primary",
        size = "md",
        loading = false,
        circle = false,
        square = false,
        block = false,
        active = false,
        class: className = "",
        children,
        ...rest
    }: Props = $props();

    const variantClasses = {
        primary: "btn-primary",
        secondary: "btn-secondary",
        accent: "btn-accent",
        ghost: "btn-ghost",
        link: "btn-link",
        outline: "btn-outline",
        error: "btn-error",
        warning: "btn-warning",
        success: "btn-success",
        info: "btn-info"
    };

    const sizeClasses = {
        xs: "btn-xs",
        sm: "btn-sm",
        md: "", // Default
        lg: "btn-lg"
    };

    let combinedClasses = $derived([
        "btn transition-colors duration-100",
        "border-2 border-slate-900 rounded-md shadow-none active:bg-slate-900 active:text-white",
        variantClasses[variant] || "",
        sizeClasses[size] || "",
        circle ? "btn-circle" : "",
        square ? "btn-square" : "",
        block ? "btn-block" : "",
        active ? "btn-active" : "",
        className
    ].filter(Boolean).join(" "));
</script>

<button 
    class={combinedClasses} 
    disabled={loading || rest.disabled} 
    {...rest}
>
    {#if loading}
        <span class="loading loading-spinner"></span>
    {/if}
    {@render children?.()}
</button>
