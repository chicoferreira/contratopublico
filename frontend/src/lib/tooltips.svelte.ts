// Gives the pointer time to reach the link in the tooltip.
export const TOOLTIP_CLOSE_DELAY = 200;

// The card whose tooltip can be open. As they close with a delay, moving quickly between cards would
// otherwise show two at once.
export const tooltipOwner = $state<{ id?: string }>({});
