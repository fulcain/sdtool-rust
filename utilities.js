function getMdcInfo(str) {
    /*
Owner
Vehicle
License Plate
Plate Version
Latest Plate Record
VIN:
Phone Number
Total Charges
Total Citations
Total Imprisonments
Matei Knight
Manchez
HBJJWOHO
2
HBJJWOHO (2)
7NHCAHJA1WTCVA000
4651214
86
130
32
    */

    // Split the string by space to get each part as an array element
    console.log('str', str);
    let result = str.trim().split(" ");

    return {
        ro: `${result[18]} ${result[19]}`,
        vehicle: result[20],
        plate: result[21],
        phone: result[26],
        vin: result[25],
    };
}

function getFormattedDate() {
    let currentDate = new Date();
    let formattedDate = currentDate.toLocaleString('en-GB', {
        day: '2-digit',
        month: '2-digit',
        year: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
        hour12: true
    });
    return formattedDate;
}

function getFormattedDMY() {
    let currentDate = new Date();
    let formattedDate = currentDate.toLocaleString('en-GB', {
        day: '2-digit',
        month: '2-digit',
        year: 'numeric',
    });
    return formattedDate;
}
function getFormattedTime() {
    let currentDate = new Date();
    let formattedDate = currentDate.toLocaleString('en-GB', {
        hour: '2-digit',
        minute: '2-digit',
    });
    return formattedDate;
}

// Input sanitization and validation functions

/**
 * Escape HTML special characters to prevent XSS attacks
 * @param {string} str - String to escape
 * @returns {string} - Escaped string
 */
function escapeHtml(str) {
    if (typeof str !== 'string') return str;
    const map = {
        '&': '&amp;',
        '<': '&lt;',
        '>': '&gt;',
        '"': '&quot;',
        "'": '&#x27;',
        '/': '&#x2F;'
    };
    return str.replace(/[&<>"'/]/g, (m) => map[m]);
}

/**
 * Sanitize string input by removing control characters and limiting length
 * @param {string} str - String to sanitize
 * @param {number} maxLength - Maximum allowed length (default: 10000)
 * @returns {string} - Sanitized string
 */
function sanitizeString(str, maxLength = 10000) {
    if (typeof str !== 'string') return '';
    // Remove control characters except newline, tab, and carriage return
    let sanitized = str.replace(/[\x00-\x08\x0B-\x0C\x0E-\x1F\x7F]/g, '');
    // Limit length
    if (sanitized.length > maxLength) {
        sanitized = sanitized.substring(0, maxLength);
    }
    return sanitized.trim();
}

/**
 * Sanitize an object recursively, applying sanitization to all string values
 * @param {any} obj - Object to sanitize
 * @param {number} maxLength - Maximum string length
 * @returns {any} - Sanitized object
 */
function sanitizeObject(obj, maxLength = 10000) {
    if (obj === null || obj === undefined) return obj;
    if (typeof obj === 'string') return sanitizeString(obj, maxLength);
    if (typeof obj === 'number' || typeof obj === 'boolean') return obj;
    if (Array.isArray(obj)) {
        return obj.map(item => sanitizeObject(item, maxLength));
    }
    if (typeof obj === 'object') {
        const sanitized = {};
        for (const key in obj) {
            if (obj.hasOwnProperty(key)) {
                // Sanitize the key as well
                const sanitizedKey = sanitizeString(key, 100);
                sanitized[sanitizedKey] = sanitizeObject(obj[key], maxLength);
            }
        }
        return sanitized;
    }
    return obj;
}

/**
 * Validate keybind value format
 * @param {string} keybind - Keybind string to validate
 * @returns {boolean} - True if valid
 */
function validateKeybind(keybind) {
    if (typeof keybind !== 'string') return false;
    // Allow format: Modifier+Key or just Key. Modifiers may be combined
    // (Ctrl+Shift+Space); valid keys are letters, numbers, arrows, function
    // keys, numpad keys and the named keys the keybind dialog offers.
    // Keep this in sync with validateKeybind in main.js.
    const modifierCombos = ['', 'Ctrl+', 'Alt+', 'Shift+', 'Ctrl+Shift+', 'Ctrl+Alt+', 'Alt+Shift+', 'Ctrl+Alt+Shift+'];
    const keyNames = '(?:[A-Za-z0-9]|Up|Down|Left|Right|F1[0-2]|F[1-9]|Num[0-9]|NumDiv|NumMult|NumSub|NumAdd|NumEnter|Space|Insert|Delete|Home|End|PageUp|PageDown|Backspace)';
    const keybindPattern = new RegExp('^(?:' + modifierCombos.map(combo => combo.replace(/\+/g, '\\+')).join('|') + ')' + keyNames + '$');
    return keybindPattern.test(keybind) && keybind.length <= 50;
}

/**
 * Validate URL format
 * @param {string} url - URL to validate
 * @returns {boolean} - True if valid URL format
 */
function validateUrl(url) {
    if (typeof url !== 'string') return false;
    try {
        const urlObj = new URL(url);
        return ['http:', 'https:'].includes(urlObj.protocol);
    } catch {
        return false;
    }
}

/**
 * Populate app version from package.json (Electron app.getVersion or fetch).
 * Updates document.title and all elements with class "app-version".
 */
function populateAppVersion() {
    let versionPromise;
    if (typeof window.electronAPI !== 'undefined' && window.electronAPI.getAppVersion) {
        versionPromise = window.electronAPI.getAppVersion();
    } else {
        versionPromise = fetch('package.json')
            .then(function (r) { return r.json(); })
            .then(function (p) { return p.version; });
    }
    versionPromise
        .then(function (version) {
            if (typeof version !== 'string') return;
            document.title = document.title.replace(/\bv[\d.]+\b/, 'v' + version);
            document.querySelectorAll('.app-version').forEach(function (el) {
                el.textContent = version;
            });
        })
        .catch(function () {});
}

if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', populateAppVersion);
} else {
    populateAppVersion();
}