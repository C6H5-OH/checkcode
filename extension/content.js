// Detects verification code input fields on the page
(function () {
  const CODE_INPUT_SELECTORS = [
    'input[name*="code"]',
    'input[name*="verify"]',
    'input[name*="otp"]',
    'input[name*="pin"]',
    'input[name*="captcha"]',
    'input[name*="sms"]',
    'input[type="text"][maxlength="4"]',
    'input[type="text"][maxlength="5"]',
    'input[type="text"][maxlength="6"]',
    'input[type="text"][maxlength="7"]',
    'input[type="text"][maxlength="8"]',
    'input[inputmode="numeric"]',
    'input[autocomplete="one-time-code"]',
    'input[autocomplete="otp"]',
  ];

  // Also check label/placeholder text
  const CODE_KEYWORDS = [
    "验证码", "verification code", "verify code", "confirm code",
    "otp", "one-time", "sms code", "enter code",
  ];

  function findCodeInputs() {
    const inputs = new Set();

    // Match by selectors
    for (const selector of CODE_INPUT_SELECTORS) {
      document.querySelectorAll(selector).forEach((el) => inputs.add(el));
    }

    // Match by label/placeholder containing keywords
    document.querySelectorAll("input[type='text'], input[type='tel'], input[type='number'], input:not([type])").forEach((input) => {
      const text = [
        input.getAttribute("placeholder") || "",
        input.getAttribute("aria-label") || "",
        input.getAttribute("name") || "",
        input.getAttribute("id") || "",
      ].join(" ").toLowerCase();

      // Check associated label
      if (input.id) {
        const label = document.querySelector(`label[for="${input.id}"]`);
        if (label) text += " " + label.textContent.toLowerCase();
      }

      for (const keyword of CODE_KEYWORDS) {
        if (text.includes(keyword)) {
          inputs.add(input);
          break;
        }
      }
    });

    return [...inputs];
  }

  function fillCode(code) {
    const inputs = findCodeInputs();
    if (inputs.length === 0) {
      console.log("[CheckCode] No verification code input found on page");
      return false;
    }

    // If multiple inputs (e.g., separate digit boxes), try to distribute
    if (inputs.length > 1 && code.length === inputs.length) {
      inputs.forEach((input, i) => {
        setInputValue(input, code[i]);
      });
    } else {
      // Fill the first matching input with the full code
      setInputValue(inputs[0], code);
    }

    console.log(`[CheckCode] Filled code into ${inputs.length} input(s)`);
    return true;
  }

  function setInputValue(input, value) {
    // Use native setter to work with React/Vue frameworks
    const nativeSetter = Object.getOwnPropertyDescriptor(
      HTMLInputElement.prototype,
      "value"
    ).set;
    nativeSetter.call(input, value);

    // Dispatch events that frameworks listen to
    input.dispatchEvent(new Event("input", { bubbles: true }));
    input.dispatchEvent(new Event("change", { bubbles: true }));
  }

  // Listen for fill requests from background script
  chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
    if (message.type === "fill_code") {
      const success = fillCode(message.code);
      sendResponse({ success });
    }
  });

  // Observe DOM for dynamically added inputs
  const observer = new MutationObserver(() => {
    // Re-scan when DOM changes (SPA navigation, dynamic forms)
  });
  observer.observe(document.body, { childList: true, subtree: true });

  console.log("[CheckCode] Content script loaded");
})();
