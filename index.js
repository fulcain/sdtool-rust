var settings = {};
var keybinds = {};
var sib = {};

var menuStack = []; // Stack to keep track of menu navigation
var indexStack = [];
var currentMenu = menu; // Start with the top-level menu
let currentIndex = 0; // Initialize navigation index
var inProgress = false;

window.electronAPI.on("settings", (data) => {
  console.log('settings', data);
  settings = data || {};
  settings.menu_visibility = settings.menu_visibility || {};
  generateMenu();
  currentMenu = menu;
  populateMenu(currentMenu);

  if (settings['on_duty_defaults'] == undefined || !settings['on_duty_defaults']) {
    settings['on_duty_1'] = "/melow takes off their civilian clothes, puts them in their locker and puts on their duty uniform";
    settings['on_duty_2'] = "/melow grabs a bodycam from the charging dock, afixes it to their chest and turns it on";
    settings['on_duty_3'] = "/dolow Is on and recording";
    settings['on_duty_defaults'] = true;
  }
});

window.electronAPI.on("keybinds", (data) => {
  console.log('keybinds', data);
  keybinds = data;
  generateMenu();
  currentMenu = menu;
  populateMenu(currentMenu);
});

window.electronAPI.on("sib", (data) => {
  console.log('sib', data);
  sib = data;
  generateMenu();
  currentMenu = menu;
  populateMenu(currentMenu);
});

window.electronAPI.on("message", (data) => {
  $("#footer")
    .removeClass("bg-success, bg-danger, bg-warning")
    .addClass(`bg-${data.type}`)
    .html(data.message)
    .fadeIn('fast')
    .delay(1000)
    .queue(function (next) {
      $(this).fadeOut('fast');
      next();
    });
});

async function executeActions(item, actions) {
  markInProgress();
  for (const action of actions) {
    if (action.settingsImport) {
      const result = await window.electronAPI.importExportSettings(action.settingsImport);
      if (result?.success) {
        Swal.fire({
          title: action.settingsImport === 'import' ? 'Settings imported' : 'Settings exported',
          text: action.settingsImport === 'import' ? 'Restart sdtool to apply the imported settings.' : 'Your settings were exported successfully.',
          icon: 'success'
        });
      }
    }

    if (action.sendkey) {
      console.log("sendkey", action.sendkey);
      await window.electronAPI.sendEvent("send-key", action.sendkey);
    }

    if (action.sendstring) {
      console.log("sendstring", action.sendstring);
      await window.electronAPI.sendEvent("send-string", action.sendstring);
    }

    if (action.send) {
      const isTrace = String(action.send).trim().startsWith("/trace ");
      if (isTrace) {
        const cooldownSeconds = Number(settings.trace_cooldown_seconds) || 20;
        const lastTime = settings.last_trace_time || 0;
        const elapsed = (Date.now() - lastTime) / 1000;
        if (elapsed < cooldownSeconds) {
          const endTime = lastTime + cooldownSeconds * 1000;
          const updateFooter = () => {
            const remaining = Math.ceil((endTime - Date.now()) / 1000);
            if (remaining <= 0) {
              inProgress = false;
              $("#footer")
                .removeClass("bg-warning")
                .addClass("bg-success")
                .html("Ready")
                .delay(750)
                .queue(function (next) {
                  $(this).fadeOut();
                  next();
                });
              return true;
            }
            $("#footer")
              .removeClass("bg-success, bg-danger")
              .addClass("bg-warning")
              .html("Trace cooldown: " + remaining + "s")
              .show();
            return false;
          };
          $("#footer").stop(true, true);
          updateFooter();
          const intervalId = setInterval(() => {
            if (updateFooter()) {
              clearInterval(intervalId);
            }
          }, 1000);
          return;
        }
      }
      console.log("send", action.send);
      await window.electronAPI.sendEvent("send", action.send);
      if (isTrace) {
        settings.last_trace_time = Date.now();
        window.electronAPI.sendEvent("settings", settings, null);
      }
    }

    if (action.delay) {
      const configuredDelay = Number(settings.command_delay_ms);
      const delay = Number.isFinite(configuredDelay) && configuredDelay >= 0
        ? configuredDelay
        : 1500;
      console.log("delay", delay);
      await new Promise((resolve) => setTimeout(resolve, delay));
    }

    // Guard: only settings-requirement actions carry an ARRAY of setting names
    // (e.g. { required: ["badge"] }). Keybind actions use a boolean flag
    // (e.g. { keybind: "up", required: true }) and must not hit this block,
    // otherwise true.forEach(...) throws and leaves the app stuck "In Progress".
    if (Array.isArray(action.required)) {
      console.log("required", action.required);
      let breakActions = false;
      action.required.forEach((item, index) => {
        if (!settings[item]) {
          breakActions = true;
          Swal.fire({
            title: "Setting Required",
            text: item,
            type: "error",
          });
        }
      });
      if (breakActions) {
        markFailed();
        return;
      }
    }

    if (action.setting) {
      console.log("setting", action.setting);
      await window.electronAPI.sendEvent("focus", null);
      let result = await Swal.fire({
        text: item.name,
        input: "text", // Set the type of input
        inputAttributes: {
          autocapitalize: "off",
        },
        showCancelButton: true,
        confirmButtonText: "Save",
        showLoaderOnConfirm: true,
        preConfirm: (inputValue) => {
          return inputValue; // Return the entered name
        },
        allowOutsideClick: () => !Swal.isLoading(),
      });

      if (result.isConfirmed) {
        await window.electronAPI.sendEvent("blur", null);
        console.log("setting input:", result.value);
        // Keep the delay numeric and within a practical range; other settings remain text.
        if (action.setting === "command_delay_ms") {
          const value = Number.parseInt(result.value, 10);
          if (!Number.isFinite(value) || value < 0 || value > 30000) {
            await Swal.fire("Invalid delay", "Enter a number from 0 to 30000 milliseconds.", "error");
            markCompleted();
            return;
          }
          settings[action.setting] = value;
        } else {
          settings[action.setting] = sanitizeString(result.value || '', 10000);
        }
        refreshMenu();
        window.electronAPI.sendEvent("settings", settings, null);
        console.log("settings", settings);
      }
    }

    if (action.keybind) {
      console.log("keybind", action.keybind);
      await window.electronAPI.sendEvent("focus", null);
      
      // Parse existing keybind value
      const currentValue = keybinds[action.keybind] || "";
      let currentModifier = "";
      let currentKey = "";
      
      if (currentValue) {
        const parts = currentValue.split("+");
        if (parts.length >= 2) {
          // Every leading part is a modifier and the last part is the key, so
          // re-saving an existing keybind cannot silently drop Ctrl+Shift.
          currentKey = parts[parts.length - 1];
          currentModifier = parts.slice(0, -1).join("+");
        } else {
          currentKey = currentValue;
        }
      }
      
      // Generate key options
      const keyOptions = [];
      
      // Numbers
      for (let i = 0; i <= 9; i++) {
        keyOptions.push(i.toString());
      }
      
      // Letters
      for (let i = 97; i <= 122; i++) {
        keyOptions.push(String.fromCharCode(i));
      }
      
      // Arrow keys
      keyOptions.push("Up", "Down", "Left", "Right");
      
      // Function keys
      for (let i = 1; i <= 12; i++) {
        keyOptions.push(`F${i}`);
      }
      
      // Numpad numbers
      for (let i = 0; i <= 9; i++) {
        keyOptions.push(`Num${i}`);
      }
      
      // Numpad operators
      keyOptions.push("NumDiv", "NumMult", "NumSub", "NumAdd", "NumEnter");

      // Named keys (Space is the focus hotkey's default; the rest cover the
      // usual non-letter binds)
      keyOptions.push("Space", "Insert", "Delete", "Home", "End", "PageUp", "PageDown", "Backspace");

      // Build modifier dropdown HTML (escape HTML to prevent XSS)
      let modifierOptions = '<option value="">(blank)</option>';
      const modifiers = ["Ctrl", "Alt", "Shift", "Ctrl+Shift", "Ctrl+Alt", "Alt+Shift", "Ctrl+Alt+Shift"];
      // Keep an unusual saved combination (e.g. Shift+Ctrl) selectable.
      if (currentModifier && !modifiers.includes(currentModifier)) modifiers.push(currentModifier);
      modifiers.forEach(mod => {
        const selected = currentModifier === mod ? "selected" : "";
        const escapedMod = escapeHtml(mod);
        modifierOptions += `<option value="${escapedMod}" ${selected}>${escapedMod}</option>`;
      });
      
      // Build key dropdown HTML (escape HTML to prevent XSS)
      let keyOptionsHtml = '<option value="">Select a key</option>';
      keyOptions.forEach(key => {
        const selected = currentKey === key ? "selected" : "";
        const escapedKey = escapeHtml(key);
        keyOptionsHtml += `<option value="${escapedKey}" ${selected}>${escapedKey}</option>`;
      });
      
      // Create HTML for the two dropdowns
      const htmlContent = `
        <div style="display: flex; gap: 10px; align-items: center; margin-top: 20px;">
          <select id="modifierSelect" style="flex: 1; padding: 8px; border: 1px solid #ddd; border-radius: 4px;">
            ${modifierOptions}
          </select>
          <select id="keySelect" style="flex: 1; padding: 8px; border: 1px solid #ddd; border-radius: 4px;">
            ${keyOptionsHtml}
          </select>
        </div>
      `;
      
      let result = await Swal.fire({
        title: item.name,
        html: htmlContent,
        showCancelButton: true,
        confirmButtonText: "Save",
        showLoaderOnConfirm: true,
        didOpen: () => {
          // Focus on the first dropdown when dialog opens
          document.getElementById('modifierSelect').focus();
        },
        preConfirm: () => {
          const modifier = document.getElementById('modifierSelect').value;
          const key = document.getElementById('keySelect').value;
          
          if (!key) {
            Swal.showValidationMessage('Please select a key');
            return false;
          }
          
          // Format: Modifier+Key or just Key if no modifier
          let newKeybindValue;
          if (modifier) {
            newKeybindValue = `${modifier}+${key}`;
          } else {
            newKeybindValue = key;
          }
          
          // Get keybind display names including custom keybinds
          const keybindDisplayNames = {
            'up': 'Navigate Up',
            'down': 'Navigate Down',
            'back': 'Go Back / Close Menu',
            'enter': 'Enter / Select',
            'focus_app': 'Focus SD Tool',
            'copy_lp': 'Copy LP from Chat',
            'cruise_80': '/cruise 80',
            'cruise_120': '/cruise 120',
            'cruise_145': '/cruise 145',
            'gate': '/gate',
            'setcall': '/setcall -1',
            'delcruiser': '/delcruiser',
            'paytoll': '/paytoll',
            'take_stinger': '/takestinger',
            'remove_blockade': '/removeblockade',
            'remove_all_blockades': '/removeallblockades'
          };
          
          // Add custom keybinds to display names
          if (settings.custom_keybinds) {
            settings.custom_keybinds.forEach(custom => {
              keybindDisplayNames[custom.id] = custom.name;
            });
          }
          
          // Sanitize and validate keybind value
          const sanitizedKeybind = sanitizeString(newKeybindValue, 50);
          if (!validateKeybind(sanitizedKeybind)) {
            Swal.showValidationMessage('Invalid keybind format');
            return false;
          }
          
          // Check all keybinds except the one being edited
          for (const [keybindId, keybindValue] of Object.entries(keybinds)) {
            if (keybindId !== action.keybind && keybindValue === sanitizedKeybind) {
              const conflictingName = keybindDisplayNames[keybindId] || keybindId;
              Swal.showValidationMessage(`This keybind is already in use by: ${escapeHtml(conflictingName)}`);
              return false;
            }
          }
          
          // For required keybinds, ensure a value is set
          if (action.required && !sanitizedKeybind) {
            Swal.showValidationMessage('This keybind is required and must be set');
            return false;
          }
          
          return sanitizedKeybind;
        },
        allowOutsideClick: () => !Swal.isLoading(),
      });

      if (result.isConfirmed) {
        await window.electronAPI.sendEvent("blur", null);
        console.log("keybind input:", result.value);
        keybinds[action.keybind] = result.value || null;
        refreshMenu();
        window.electronAPI.sendEvent("keybinds", keybinds, null);
        console.log("keybinds", keybinds);
        Swal.fire({
          title: 'Keybind saved successfully',
          text: 'Restart the application to apply the changes',
        });
      } else {
        await window.electronAPI.sendEvent("blur", null);
      }
    }

    if (action.addDepartmentRadio) {
      await window.electronAPI.sendEvent("focus", null);
      const nameResult = await Swal.fire({
        title: "Add Department Radio Call",
        text: "Enter a name for this call",
        input: "text",
        showCancelButton: true,
        confirmButtonText: "Next",
        inputValidator: (value) => value ? undefined : "Please enter a name",
      });
      if (!nameResult.isConfirmed) {
        await window.electronAPI.sendEvent("blur", null);
        return;
      }
      const messageResult = await Swal.fire({
        title: "Add Department Radio Call",
        text: "Enter the full command starting with /dep (e.g., /dep SD to PD, <your message>). The description is set automatically.",
        input: "text",
        inputPlaceholder: "/dep SD to PD, ...",
        showCancelButton: true,
        confirmButtonText: "Save",
        inputValidator: (value) => {
          if (!value) return "Please enter a message";
          return undefined;
        },
      });
      if (messageResult.isConfirmed) {
        let raw = sanitizeString(messageResult.value || '', 2000).replace(/[.]+$/, '');
        // Make sure the command uses /dep (prepend it if the user forgot).
        if (!/^\/dep\b/i.test(raw)) raw = `/dep ${raw}`;
        const message = raw.replace(/\s+/g, ' ');
        // Auto description: same text without the leading /dep.
        const description = message.replace(/^\/dep\s+/i, '');
        settings.custom_department_radio = settings.custom_department_radio || [];
        settings.custom_department_radio.push({
          id: `department_radio_${Date.now()}`,
          name: sanitizeString(nameResult.value || '', 100),
          message,
          description,
        });
        // Save first, then refresh — never let a refresh error lose the change.
        window.electronAPI.sendEvent("settings", settings, null);
        refreshMenu();
      }
      await window.electronAPI.sendEvent("blur", null);
    }

    if (action.editDepartmentRadio) {
      const callId = action.editDepartmentRadio;
      const isBuiltin = action.isBuiltin;
      console.log("editDepartmentRadio", callId, "builtin:", isBuiltin);

      // Always clear the in-progress footer, even on cancel or error, so the
      // app is never stuck in "In Progress".
      try {
        await doEditDepartmentRadio(callId, isBuiltin);
      } catch (error) {
        console.error("editDepartmentRadio failed:", error);
      } finally {
        markCompleted();
      }
    }

    if (action.deleteDepartmentRadio) {
      const callId = action.deleteDepartmentRadio;
      const isBuiltin = action.isBuiltin;
      console.log("deleteDepartmentRadio", callId, "builtin:", isBuiltin);

      // Same guarantee: never leave the footer stuck in "In Progress".
      try {
        await doDeleteDepartmentRadio(callId, isBuiltin);
      } catch (error) {
        console.error("deleteDepartmentRadio failed:", error);
      } finally {
        markCompleted();
      }
    }

    if (action.addKeybind) {
      console.log("addKeybind");
      await window.electronAPI.sendEvent("focus", null);
      
      // Prompt for keybind name
      const nameResult = await Swal.fire({
        title: "Add Custom Keybind",
        text: "Enter a name for this keybind",
        input: "text",
        inputAttributes: {
          autocapitalize: "off",
        },
        showCancelButton: true,
        confirmButtonText: "Next",
        inputValidator: (value) => {
          if (!value) {
            return "Please enter a name";
          }
        },
      });

      if (!nameResult.isConfirmed) {
        await window.electronAPI.sendEvent("blur", null);
        return;
      }

      // Prompt for command
      const commandResult = await Swal.fire({
        title: "Add Custom Keybind",
        text: "Enter the command to execute (e.g., /cruise 80)",
        input: "text",
        inputAttributes: {
          autocapitalize: "off",
        },
        showCancelButton: true,
        confirmButtonText: "Next",
        inputValidator: (value) => {
          if (!value) {
            return "Please enter a command";
          }
        },
      });

      if (!commandResult.isConfirmed) {
        await window.electronAPI.sendEvent("blur", null);
        return;
      }

      // Generate unique ID for custom keybind
      const customId = `custom_${Date.now()}`;
      
      // Initialize custom_keybinds array if it doesn't exist
      if (!settings.custom_keybinds) {
        settings.custom_keybinds = [];
      }
      
      // Sanitize user input before saving
      const sanitizedName = sanitizeString(nameResult.value || '', 100);
      const sanitizedCommand = sanitizeString(commandResult.value || '', 1000);
      
      // Add custom keybind metadata
      settings.custom_keybinds.push({
        id: customId,
        name: sanitizedName,
        command: sanitizedCommand,
      });
      
      // Initialize empty keybind value
      keybinds[customId] = null;
      
      // Save settings and keybinds
      refreshMenu();
      window.electronAPI.sendEvent("settings", settings, null);
      window.electronAPI.sendEvent("keybinds", keybinds, null);
      
      await window.electronAPI.sendEvent("blur", null);
      Swal.fire({
        title: 'Custom keybind added',
        text: 'You can now assign a keybind to it',
      });
    }

    if (action.deleteKeybind) {
      const keybindId = action.deleteKeybind;
      console.log("deleteKeybind", keybindId);
      await window.electronAPI.sendEvent("focus", null);
      
      const confirmResult = await Swal.fire({
        title: 'Delete Keybind?',
        text: `Are you sure you want to delete "${item.name}"?`,
        icon: 'warning',
        showCancelButton: true,
        confirmButtonText: 'Delete',
        cancelButtonText: 'Cancel',
        confirmButtonColor: '#d33',
      });

      if (confirmResult.isConfirmed) {
        // Remove keybind value
        delete keybinds[keybindId];
        
        // If it's a custom keybind, remove from custom_keybinds array
        if (action.isCustom && settings.custom_keybinds) {
          settings.custom_keybinds = settings.custom_keybinds.filter(
            custom => custom.id !== keybindId
          );
          window.electronAPI.sendEvent("settings", settings, null);
        }
        
        // If it's a built-in keybind, add to deleted_keybinds array
        if (action.isBuiltIn) {
          if (!settings.deleted_keybinds) {
            settings.deleted_keybinds = [];
          }
          if (!settings.deleted_keybinds.includes(keybindId)) {
            settings.deleted_keybinds.push(keybindId);
          }
          window.electronAPI.sendEvent("settings", settings, null);
        }
        
        refreshMenu();
        window.electronAPI.sendEvent("keybinds", keybinds, null);
        
        // Navigate back one level in the menu
        if (menuStack.length > 0) {
          currentMenu = menuStack.pop();
          currentIndex = indexStack.pop();
          populateMenu(currentMenu);
          highlightCurrent(document.querySelectorAll("table tbody tr"), currentIndex);
        }
        
        await window.electronAPI.sendEvent("blur", null);
        Swal.fire({
          title: 'Keybind deleted',
          text: 'Restart the application to apply the changes',
        });
      } else {
        await window.electronAPI.sendEvent("blur", null);
      }
    }

    if (action.editKeybind) {
      const keybindId = action.editKeybind;
      console.log("editKeybind", keybindId);
      await window.electronAPI.sendEvent("focus", null);
      
      const customKeybind = settings.custom_keybinds?.find(c => c.id === keybindId);
      if (!customKeybind) {
        await window.electronAPI.sendEvent("blur", null);
        return;
      }
      
      // Prompt for new name
      const nameResult = await Swal.fire({
        title: "Edit Keybind Name",
        text: "Enter a new name for this keybind",
        input: "text",
        inputValue: customKeybind.name,
        inputAttributes: {
          autocapitalize: "off",
        },
        showCancelButton: true,
        confirmButtonText: "Next",
        inputValidator: (value) => {
          if (!value) {
            return "Please enter a name";
          }
        },
      });

      if (!nameResult.isConfirmed) {
        await window.electronAPI.sendEvent("blur", null);
        return;
      }

      // Prompt for new command
      const commandResult = await Swal.fire({
        title: "Edit Keybind Command",
        text: "Enter the command to execute",
        input: "text",
        inputValue: customKeybind.command,
        inputAttributes: {
          autocapitalize: "off",
        },
        showCancelButton: true,
        confirmButtonText: "Save",
        inputValidator: (value) => {
          if (!value) {
            return "Please enter a command";
          }
        },
      });

      if (commandResult.isConfirmed) {
        // Sanitize user input before updating
        customKeybind.name = sanitizeString(nameResult.value || '', 100);
        customKeybind.command = sanitizeString(commandResult.value || '', 1000);
        
        refreshMenu();
        window.electronAPI.sendEvent("settings", settings, null);
        
        await window.electronAPI.sendEvent("blur", null);
        Swal.fire({
          title: 'Keybind updated successfully',
          text: 'Restart the application to apply the changes',
        });
      } else {
        await window.electronAPI.sendEvent("blur", null);
      }
    }

    if (action.mdc) {
      await window.electronAPI.sendEvent("focus", null);
      let result = await Swal.fire({
        text: item.name,
        input: "text", // Set the type of input
        inputAttributes: {
          autocapitalize: "off",
        },
        showCancelButton: true,
        confirmButtonText: "Import",
        showLoaderOnConfirm: true,
        preConfirm: (inputValue) => {
          return inputValue; // Return the entered name
        },
        allowOutsideClick: () => !Swal.isLoading(),
      });

      if (result.isConfirmed) {
        await window.electronAPI.sendEvent("blur", null);

        // Sanitize MDC input before parsing
        const sanitizedMdcInput = sanitizeString(result.value || '', 10000);
        let mdcInfo = getMdcInfo(sanitizedMdcInput);

        // Sanitize parsed MDC data before saving
        settings[action.mdc[0]] = sanitizeString(mdcInfo.ro || '', 200);
        settings[action.mdc[1]] = sanitizeString(mdcInfo.vehicle || '', 200);
        settings[action.mdc[2]] = sanitizeString(mdcInfo.plate || '', 50);
        settings[action.mdc[3]] = sanitizeString(mdcInfo.vin || '', 50);
        settings[action.mdc[4]] = sanitizeString(mdcInfo.phone || '', 50);

        console.log(mdcInfo,
          settings[action.mdc[0]],
          settings[action.mdc[1]],
          settings[action.mdc[2]]
        );

        refreshMenu();
        window.electronAPI.sendEvent("settings", settings, null);
        console.log("settings", settings);
      }
    }

    if (action.setting_list) {
      console.log("setting_list", action.setting_list);
      let result = await Swal.fire({
        title: "Select a Citation",
        input: "select",
        inputOptions: action.setting_list.list.reduce(
          (obj, item) => ((obj[item.name] = item.name), obj),
          {}
        ),
        inputPlaceholder: "Select a Citation",
        showCancelButton: true,
      });

      if (result.isConfirmed) {
        await window.electronAPI.sendEvent("blur", null);
        console.log("setting_list input:", result.value);
        // Sanitize selected value before saving
        settings[action.setting_list.setting] = sanitizeString(result.value || '', 500);
        refreshMenu();
        window.electronAPI.sendEvent("settings", settings, null);
        console.log("settings", settings);
      }
    }

    if (action.toggleSetting) {
      if (action.toggleSetting === "always_on_top") {
        settings.always_on_top = settings.always_on_top !== true;
        window.electronAPI.sendEvent("window-setting", {
          setting: "always_on_top",
          value: settings.always_on_top,
        });
        refreshMenu();
        window.electronAPI.sendEvent("message", {
          type: "success",
          message: `Always on Top ${settings.always_on_top ? "enabled" : "disabled"}`
        });
      } else if (action.toggleSetting === "show_breadcrumb") {
        settings.show_breadcrumb = settings.show_breadcrumb === false;
        updateBreadcrumb();
        refreshMenu();
      } else if (action.toggleSetting === "refocus_tool_after_click") {
        settings.refocus_tool_after_click = settings.refocus_tool_after_click === false;
        refreshMenu();
        window.electronAPI.sendEvent("message", {
          type: "success",
          message: `Focus Tool After Clicking ${settings.refocus_tool_after_click ? "enabled" : "disabled"}`
        });
      }
      window.electronAPI.sendEvent("settings", settings, null);
    }

    if (action.toggleMenu) {
      const visibility = { ...(settings.menu_visibility || {}) };
      const wasEnabled = visibility[action.toggleMenu] !== false;
      visibility[action.toggleMenu] = !wasEnabled;
      settings.menu_visibility = visibility;
      window.electronAPI.sendEvent("settings", settings, null);

      // Rebuild the menu but remain inside Settings > Main Menu Items.
      generateMenu();
      const settingsIndex = menu.findIndex((entry) => entry.name === "Settings");
      const settingsMenu = settingsIndex >= 0 ? menu[settingsIndex].menu : [];
      const visibilityIndex = settingsMenu.findIndex((entry) => entry.name === "Main Menu Items");
      const visibilityMenu = visibilityIndex >= 0 ? settingsMenu[visibilityIndex].menu : [];
      menuStack = [menu, settingsMenu];
      indexStack = [settingsIndex, visibilityIndex];
      currentMenu = visibilityMenu;
      currentIndex = Math.max(0, Math.min(currentIndex, currentMenu.length - 1));
      populateMenu(currentMenu);
      highlightCurrent(document.querySelectorAll("table tbody tr"), currentIndex);
      window.electronAPI.sendEvent("message", {
        type: "success",
        message: `${action.toggleMenu} ${visibility[action.toggleMenu] ? "enabled" : "disabled"}`
      });
      console.log("menu visibility", settings.menu_visibility);
    }

    if (action.set) {
      console.log("set", action.set);
      settings[action.set.setting] = action.set.value;
      refreshMenu();
      window.electronAPI.sendEvent("settings", settings, null);
      console.log("settings", settings);
    }

    if (action.navigate) {
      if (action.navigate == "back") {
        if (menuStack.length > 0) {
          currentMenu = menuStack.pop();
          currentIndex = indexStack.pop();

          populateMenu(currentMenu);
          refreshMenu();
        }
      }
    }

    if (action.generate) {
      console.log("generate", action.generate);
      if (action.generate == 'traffic_stop') {
        let report = getTrafficStopReport(settings);
        console.log("report", "traffic_stop", report);
        await window.electronAPI.sendEvent("copy-open", {
          copy: report,
          open: `https://gov.eclipse-rp.net/posting.php?mode=reply&f=1620&t=70409#preview`
        });
      }

      if (action.generate == 'impound') {
        let report = getImpoundReport(settings);
        console.log("report", "impound", report);
        await window.electronAPI.sendEvent("copy-open", {
          copy: report,
          open: `https://gov.eclipse-rp.net/posting.php?mode=reply&f=1620&t=70282#preview`
        });
      }
    }
  }
  markCompleted();
}

async function doEditDepartmentRadio(callId, isBuiltin) {
  const list = settings.custom_department_radio || [];
  const builtins = typeof ddRadioBuiltins === 'function' ? ddRadioBuiltins() : [];
  const call = list.find(c => c.id === callId)
    || builtins.find(b => b.id === callId);
  if (!call) return;

  await window.electronAPI.sendEvent("focus", null);

  const nameResult = await Swal.fire({
    title: "Edit Department Radio Call",
    text: "Edit the name",
    input: "text",
    inputValue: call.name,
    showCancelButton: true,
    confirmButtonText: "Next",
    inputValidator: (value) => value ? undefined : "Please enter a name",
  });
  if (!nameResult.isConfirmed) {
    await window.electronAPI.sendEvent("blur", null);
    return;
  }

  const messageResult = await Swal.fire({
    title: "Edit Department Radio Call",
    text: "Edit the full command (must start with /dep). The description updates automatically.",
    input: "text",
    inputValue: call.message || '',
    inputPlaceholder: "/dep SD to PD, ...",
    showCancelButton: true,
    confirmButtonText: "Save",
    inputValidator: (value) => value ? undefined : "Please enter a message",
  });
  if (messageResult.isConfirmed) {
    let raw = sanitizeString(messageResult.value || '', 2000).replace(/[.]+$/, '');
    if (!/^\/dep\b/i.test(raw)) raw = `/dep ${raw}`;
    const message = raw.replace(/\s+/g, ' ');

    if (isBuiltin) {
      let entry = list.find(c => c.id === callId);
      if (!entry) {
        const base = builtins.find(b => b.id === callId);
        entry = { id: callId, isBuiltin: true, name: base.name, message: base.message };
        settings.custom_department_radio.push(entry);
      }
      entry.name = sanitizeString(nameResult.value || '', 100);
      entry.message = message;
      entry.description = message.replace(/^\/dep\s+/i, '');
    } else {
      call.name = sanitizeString(nameResult.value || '', 100);
      call.message = message;
      call.description = message.replace(/^\/dep\s+/i, '');
    }
    // Save first, then refresh — never let a refresh error lose the change.
    window.electronAPI.sendEvent("settings", settings, null);
    refreshMenu();
  }
  await window.electronAPI.sendEvent("blur", null);
}

async function doDeleteDepartmentRadio(callId, isBuiltin) {
  await window.electronAPI.sendEvent("focus", null);
  const confirmResult = await Swal.fire({
    title: 'Delete Call?',
    text: 'Are you sure you want to delete this department radio call?',
    icon: 'warning',
    showCancelButton: true,
    confirmButtonText: 'Delete',
    cancelButtonText: 'Cancel',
    confirmButtonColor: '#d33',
  });
  if (confirmResult.isConfirmed) {
    if (isBuiltin) {
      settings.deleted_department_radio = settings.deleted_department_radio || [];
      if (!settings.deleted_department_radio.includes(callId)) {
        settings.deleted_department_radio.push(callId);
      }
      settings.custom_department_radio = (settings.custom_department_radio || []).filter(c => c.id !== callId);
    } else {
      settings.custom_department_radio = (settings.custom_department_radio || []).filter(c => c.id !== callId);
    }
    // Save first, then refresh — never let a refresh error lose the change.
    window.electronAPI.sendEvent("settings", settings, null);
    refreshMenu();
  }
  await window.electronAPI.sendEvent("blur", null);
}

function refreshMenu() {
  generateMenu();
  menuStack = [];
  console.log("indexStack", indexStack);
  currentMenu = menu;
  for (let index in indexStack) {
    menuStack.push(currentMenu);
    currentMenu = currentMenu[indexStack[index]].menu;
  }
  populateMenu(currentMenu); // Refresh the UI to reflect the change
  highlightCurrent(document.querySelectorAll("table tbody tr"), currentIndex);
}

function markInProgress() {
  console.log("markInProgress", inProgress);
  inProgress = true;
  $("#footer")
    .removeClass("bg-success, bg-danger, bg-warning")
    .addClass("bg-warning")
    .html("In Progress")
    .fadeIn();
}

function markCompleted() {
  console.log("markCompleted", inProgress);
  inProgress = false;
  $("#footer")
    .removeClass("bg-success, bg-danger, bg-warning")
    .addClass("bg-success")
    .html("Completed")
    .fadeIn()
    .delay(750)
    .queue(function (next) {
      $(this).fadeOut();
      next();
    });
}

function markFailed() {
  console.log("markFailed", inProgress);
  inProgress = false;
  $("#footer")
    .removeClass("bg-success, bg-danger, bg-warning")
    .addClass("bg-danger")
    .html("Failed")
    .fadeIn()
    .delay(750)
    .queue(function (next) {
      $(this).fadeOut();
      next();
    });
}

document.addEventListener("DOMContentLoaded", () => {
  populateMenu(currentMenu);

  // Header back button: same behaviour as the back hotkey.
  document.getElementById("back-button")?.addEventListener("click", () => {
    goBack();
    highlightCurrent(document.querySelectorAll("table tbody tr"), currentIndex);
  });

  window.electronAPI.handleKeyPress((event, key) => {
    const items = document.querySelectorAll("table tbody tr");
    switch (key) {
      case "Up":
        currentIndex -= 1;
        if (currentIndex < 0) currentIndex = items.length - 1;
        break;
      case "Down":
        currentIndex += 1;
        if (currentIndex >= items.length) currentIndex = 0;
        break;
      case "Enter":
        activateCurrent(false);
        break;
      case "Back":
        goBack();
        break;
    }
    highlightCurrent(document.querySelectorAll("table tbody tr"), currentIndex);
  });
});

// Step one menu up, the same thing the back hotkey (default Ctrl+Shift+Left)
// does. Shared by the hotkey handler and the on-screen back button. Does
// nothing at the top level, where there is nothing to go back to.
function goBack() {
  if (menuStack.length > 0) {
    currentMenu = menuStack.pop();
    currentIndex = indexStack.pop();

    populateMenu(currentMenu);
  }
}

// Open the row at currentIndex: a row with a submenu is entered, an action row
// is run. `fromMouse` marks an action that came from a click so the main
// process knows to hand focus back to this window once the command is typed.
function activateCurrent(fromMouse = false) {
  const selectedItem = currentMenu[currentIndex];
  if (!selectedItem) return;

  if (selectedItem.menu && selectedItem.menu.length > 0) {
    menuStack.push(currentMenu);
    indexStack.push(currentIndex);
    currentMenu = selectedItem.menu;
    currentIndex = 0; // Reset index for submenu
    populateMenu(currentMenu);
    return;
  }

  if (
    selectedItem.actions &&
    selectedItem.actions.length > 0 &&
    !inProgress
  ) {
    window.electronAPI.sendEvent("mouse-action", { fromMouse: !!fromMouse });
    executeActions(selectedItem, selectedItem.actions);
  }
}

// Windows reports both clicks of a double click, so a repeat of the same row
// inside this window is ignored, otherwise a fast double click would open a
// menu and then immediately run whatever landed under the cursor.
const CLICK_DEBOUNCE_MS = 400;
let lastClickIndex = -1;
let lastClickTick = 0;

function handleRowClick(index) {
  const now = Date.now();
  if (index === lastClickIndex && now - lastClickTick < CLICK_DEBOUNCE_MS) {
    lastClickTick = now;
    return;
  }
  lastClickIndex = index;
  lastClickTick = now;
  currentIndex = index;
  highlightCurrent(document.querySelectorAll("table tbody tr"), index);
  activateCurrent(true);
}

function updateBreadcrumb() {
  const breadcrumb = document.getElementById("breadcrumb");
  if (!breadcrumb) return;
  if (settings.show_breadcrumb === false) {
    breadcrumb.style.display = "none";
    return;
  }
  breadcrumb.style.display = "";
  const labels = ["Home"];
  let menuLevel = menu;
  for (const parentIndex of indexStack) {
    const parent = menuLevel?.[parentIndex];
    if (!parent) break;
    labels.push(String(parent.name).replace(/^[✓✗]\s*/, ""));
    menuLevel = parent.menu;
  }
  breadcrumb.textContent = labels.join("  ›  ");
}

function populateMenu(menuItems) {
  updateBreadcrumb();
  const tbody = document.querySelector("table tbody");
  tbody.innerHTML = ""; // Clear the table for the new menu

  menuItems.forEach((item, index) => {
    if (!item || typeof item !== 'object') return;
    if (Object.keys(item).length <= 0) return;

    const row = tbody.insertRow();
    row.id = `menu-item-${index}`; // Add an ID to the row for anchor navigation

    let iconCell = row.insertCell();
    iconCell.innerHTML = item.icon;
    iconCell.style.width = "30px";
    iconCell.style.color = "#555";

    let name = item.name;
    let nameCell = row.insertCell();
      // Escape HTML to prevent XSS
      const escapedName = escapeHtml(name);
      nameCell.innerHTML = `<h6><a href="#menu-item-${index}" class="menu-link">${escapedName}</a></h6>`;
      if (item.description) {
        const escapedDescription = escapeHtml(item.description);
        nameCell.innerHTML += `<small class='text-400'>${escapedDescription}</small>`;
      }

    let actionsCell = row.insertCell();
    actionsCell.style.textAlign = "right";
    actionsCell.style.width = "25px";
    if (item.menu && item.menu.length > 0) {
      actionsCell.innerHTML = '<i class="fa-solid fa-chevron-right text-danger"></i>';
    } else if (item.actions) {
      actionsCell.innerHTML = '<i class="fa-solid fa-bolt text-warning"></i>';
    } else {
      actionsCell.innerHTML = "";
    }

    if (index === 0) {
      highlightCurrent(document.querySelectorAll("table tbody tr"), 0);
    }

    // Mouse support: one left click selects the row and opens / runs it, exactly
    // like the select hotkey. Hovering marks the row that would be clicked.
    row.style.cursor = "pointer";
    row.addEventListener("mouseenter", () => {
      if (index !== currentIndex) row.classList.add("hovered");
    });
    row.addEventListener("mouseleave", () => {
      row.classList.remove("hovered");
    });
    row.addEventListener("click", (event) => {
      // highlightCurrent scrolls by clicking the row's anchor; ignore those
      // synthetic clicks so they cannot open the row again.
      if (event.isTrusted === false) return;
      event.preventDefault();
      handleRowClick(index);
    });
  });

  updateBackButton();
}

// The back button in the header sits next to the breadcrumb and mirrors the
// back hotkey: it is only clickable when a submenu is open.
function updateBackButton() {
  const button = document.getElementById("back-button");
  if (!button) return;
  const canGoBack = menuStack.length > 0;
  button.style.display = canGoBack ? "" : "none";
  button.disabled = !canGoBack;
}


function highlightCurrent(items, index) {
  items.forEach((item, i) => {
    if (i === index) {
      item.classList.add("selected");
      // Navigate to the anchor
      const anchor = item.querySelector("a.menu-link");
      if (anchor) {
        anchor.click(); // This will navigate directly to the anchor tag
      }
    } else {
      item.classList.remove("selected");
    }
  });
}






