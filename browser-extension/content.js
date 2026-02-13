// Vlair Password Manager — Content Script
// Detects login forms and fills credentials when instructed by the popup/background.

const api = typeof browser !== "undefined" ? browser : chrome;

/**
 * Find login forms on the current page.
 * Looks for password fields and nearby username/email fields.
 */
function findLoginForms() {
  const passwordFields = document.querySelectorAll('input[type="password"]');
  const forms = [];

  for (const pwField of passwordFields) {
    // Skip hidden fields
    if (pwField.offsetParent === null && !pwField.closest("[style*='display: none']")) {
      // Could be in a shadow DOM or tab — still try
    }

    const form = pwField.closest("form") || pwField.parentElement;

    // Find the username/email field — try multiple strategies
    let usernameField = null;

    // Strategy 1: autocomplete attribute
    usernameField = form?.querySelector(
      'input[autocomplete="username"], input[autocomplete="email"]'
    );

    // Strategy 2: common name/id patterns
    if (!usernameField) {
      usernameField = form?.querySelector(
        'input[name*="user" i], input[name*="email" i], input[name*="login" i], ' +
        'input[id*="user" i], input[id*="email" i], input[id*="login" i]'
      );
    }

    // Strategy 3: any text/email input that appears before the password field
    if (!usernameField) {
      const allInputs = form
        ? Array.from(form.querySelectorAll('input[type="text"], input[type="email"], input:not([type])'))
        : [];
      // Find the input that appears before the password field in DOM order
      for (const input of allInputs) {
        if (
          input.compareDocumentPosition(pwField) &
          Node.DOCUMENT_POSITION_FOLLOWING
        ) {
          usernameField = input;
          break;
        }
      }
    }

    forms.push({
      form,
      usernameField,
      passwordField: pwField,
    });
  }

  return forms;
}

/**
 * Set a field's value and dispatch realistic input events
 * so that frameworks (React, Angular, Vue) detect the change.
 */
function setFieldValue(field, value) {
  // Use the native setter to bypass React's synthetic events
  const nativeSetter = Object.getOwnPropertyDescriptor(
    HTMLInputElement.prototype,
    "value"
  )?.set;

  if (nativeSetter) {
    nativeSetter.call(field, value);
  } else {
    field.value = value;
  }

  field.dispatchEvent(new Event("input", { bubbles: true }));
  field.dispatchEvent(new Event("change", { bubbles: true }));
}

// Listen for fill commands from the background script
api.runtime.onMessage.addListener((msg, sender, sendResponse) => {
  if (msg.action === "fill_credentials") {
    const forms = findLoginForms();
    if (forms.length === 0) {
      sendResponse({ ok: false, error: "No login form found on this page" });
      return;
    }

    const { usernameField, passwordField } = forms[0];

    if (usernameField && msg.username) {
      setFieldValue(usernameField, msg.username);
    }

    if (passwordField && msg.password) {
      setFieldValue(passwordField, msg.password);
    }

    sendResponse({ ok: true });
  }

  if (msg.action === "detect_forms") {
    const forms = findLoginForms();
    sendResponse({
      ok: true,
      count: forms.length,
      url: window.location.href,
      hostname: window.location.hostname,
    });
  }
});
