// Fixed in-process validation expression. `field` and `expected` are provided
// by the caller using JSON serialization, never evaluated as script fragments.
// Other Mantine lists can remain mounted while hidden. Only the list owned by
// this actual input, after it is visible, may produce the selection event.
const listId = field?.getAttribute("aria-controls");
const list = listId ? document.getElementById(listId) : null;
if (!list || !list.getClientRects().length) return false;
const option = [...list.querySelectorAll('[role="option"]')].find(
  (item) => item.getAttribute("value") === expected
    && item.getClientRects().length
    && item.getAttribute("aria-disabled") !== "true",
);
if (!option) return false;
option.click();
return true;
