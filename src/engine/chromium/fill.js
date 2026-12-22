function (origin, href, username, password, creating) {
    "use strict";
    const current = () => this === document && window === top && isSecureContext &&
        !document.hidden && location.protocol === "https:" &&
        location.origin === origin && location.href === href;
    if (!current()) return false;
    const eligible = (field) => {
        if (!current() || !field || !field.isConnected || field.ownerDocument !== document ||
            field.matches(":disabled") || field.readOnly || field.closest("[inert],[hidden]")) return false;
        if (!field.checkVisibility({opacityProperty: true, visibilityProperty: true})) return false;
        const rect = field.getBoundingClientRect();
        if (rect.width <= 2 || rect.height <= 2) return false;
        const form = field.form;
        if (form) {
            const action = new URL(form.action || href, href);
            if (action.origin !== origin || action.username || action.password) return false;
            for (const submit of form.elements) {
                if (submit.hasAttribute("formaction") && new URL(submit.formAction, href).origin !== origin) return false;
            }
        }
        return true;
    };
    const inputs = Array.from(document.querySelectorAll("input"));
    const passwords = inputs.filter(f => f.type === "password" && eligible(f));
    const signup = f => f.autocomplete.split(/\s+/).includes("new-password");
    const choices = passwords.filter(f => signup(f) === creating);
    if (!choices.length) return false;
    const active = document.activeElement;
    const pw = choices.includes(active) ? active : choices.find(f => f.form && f.form === active?.form) || choices[0];
    const form = pw.form;
    if (!creating && !choices.includes(active) && choices.length > 1 &&
        !choices.some(f => f.form && f.form === active?.form)) return false;
    const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
    const write = (field, type, value) => {
        field.focus();
        if (!eligible(field) || field.type !== type || field.form !== form) return false;
        set.call(field, value);
        field.dispatchEvent(new Event("input", {bubbles: true}));
        field.dispatchEvent(new Event("change", {bubbles: true}));
        return true;
    };
    const users = inputs.slice(0, inputs.indexOf(pw)).filter(f => f.form === form &&
        ["email", "text", "tel"].includes(f.type) && !f.autocomplete.includes("one-time-code") && eligible(f));
    const user = users.find(f => f.autocomplete.includes("username")) || users.at(-1);
    if (user && username && !write(user, user.type, username)) return false;
    if (!eligible(pw) || pw.type !== "password" || signup(pw) !== creating) return false;
    if (!write(pw, "password", password)) return false;
    if (creating && form) {
        const second = choices.find(f => f !== pw && f.form === form);
        if (second && eligible(second) && signup(second)) return write(second, "password", password);
    }
    return true;
}
