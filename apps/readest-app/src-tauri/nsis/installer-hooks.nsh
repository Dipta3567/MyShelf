; MyShelf: what the installer and the uninstaller do besides Tauri's own steps.
;
; 1. File types. Tauri's installer makes the program the default for every type that it can open,
;    also for .txt and .pdf. Here a type that belongs to another program stays with it, and MyShelf
;    only appears under "Open with". Uninstalling puts everything back.
; 2. The data of the app. It contains books that were copied into the app and all notes, so
;    "Delete the application data" asks once more.
; 3. Readest's helper for pictures in the Windows Explorer is not part of MyShelf.
;    What older versions of MyShelf left behind is removed.
;
; Test: scripts/dev/check_hooks.sh

!include "LogicLib.nsh"

!define MYSHELF_HELPER "{6B0D4C1E-52B7-4B0A-9E5D-7A3C1F9E2D48}"
!define SHELL_THUMBNAIL_HANDLER "{e357fccd-a995-4576-b01f-234630154e96}"
!define SHELL_PREVIEW_HANDLER "{8895b1c6-b41f-4c1c-a562-0d564250836f}"

;------------------------------------------------------------------------------ File types

; The names are those of `fileAssociations` in tauri.conf.json.
!macro MYSHELF_EACH_TYPE DO
    !insertmacro ${DO} "epub" "EPUB Document" 1
    !insertmacro ${DO} "mobi" "MOBI Document" 1
    !insertmacro ${DO} "azw" "AZW Document" 1
    !insertmacro ${DO} "azw3" "AZW Document" 1
    !insertmacro ${DO} "fb2" "FB2 Document" 1
    !insertmacro ${DO} "cbz" "CBZ Archive" 1
    !insertmacro ${DO} "pdf" "PDF Document" 0
    !insertmacro ${DO} "txt" "Text File" 0
    !insertmacro ${DO} "md" "Markdown Document" 0
    !insertmacro ${DO} "rbooks" "MyShelf Book Package" 1
!macroend

; An older version is installed: first back to the program from before, or Tauri's installer would
; remember MyShelf itself as "the program from before".
!macro MYSHELF_TYPE_BEFORE EXT CLASS MAY_OWN
    Push $0
    ReadRegStr $0 SHCTX "Software\Classes\.${EXT}" ""
    ${If} $0 == "${CLASS}"
        ReadRegStr $0 SHCTX "Software\Classes\.${EXT}" "${CLASS}_backup"
        ${If} $0 == "${CLASS}"
        ${OrIf} $0 == ""
            DeleteRegValue SHCTX "Software\Classes\.${EXT}" ""
        ${Else}
            WriteRegStr SHCTX "Software\Classes\.${EXT}" "" "$0"
        ${EndIf}
    ${EndIf}
    Pop $0
!macroend

; Now Tauri's installer has made MyShelf the default. MAY_OWN: it stays so if there was no other.
!macro MYSHELF_TYPE_AFTER EXT CLASS MAY_OWN
    Push $0
    ReadRegStr $0 SHCTX "Software\Classes\.${EXT}" "${CLASS}_backup"
    ${If} $0 != ""
        WriteRegStr SHCTX "Software\Classes\.${EXT}" "" "$0"
    ${ElseIf} ${MAY_OWN} = 0
        DeleteRegValue SHCTX "Software\Classes\.${EXT}" ""
    ${EndIf}
    WriteRegStr SHCTX "Software\Classes\.${EXT}\OpenWithProgids" "${CLASS}" ""
    ; With quotes, because the path of the program can contain a space.
    WriteRegStr SHCTX "Software\Classes\${CLASS}\shell\open\command" "" '"$INSTDIR\myshelf.exe" "%1"'
    Pop $0
!macroend

; Tauri's uninstaller writes the "_backup" value back. So it has to say what is true now, because
; another program may have become the default since.
!macro MYSHELF_TYPE_LEAVING EXT CLASS MAY_OWN
    Push $0
    ReadRegStr $0 SHCTX "Software\Classes\.${EXT}" ""
    ${If} $0 == "${CLASS}"
        StrCpy $0 ""
    ${EndIf}
    WriteRegStr SHCTX "Software\Classes\.${EXT}" "${CLASS}_backup" "$0"
    Pop $0
!macroend

; An empty default would hide the one that Windows has for all users.
!macro MYSHELF_TYPE_LEFT EXT CLASS MAY_OWN
    Push $0
    ReadRegStr $0 SHCTX "Software\Classes\.${EXT}" ""
    ${If} $0 == ""
        DeleteRegValue SHCTX "Software\Classes\.${EXT}" ""
    ${EndIf}
    DeleteRegValue SHCTX "Software\Classes\.${EXT}" "${CLASS}_backup"
    DeleteRegValue SHCTX "Software\Classes\.${EXT}\OpenWithProgids" "${CLASS}"
    DeleteRegKey /ifempty SHCTX "Software\Classes\.${EXT}\OpenWithProgids"
    DeleteRegKey /ifempty SHCTX "Software\Classes\.${EXT}"
    Pop $0
!macroend

;------------------------------------------------------------------------------ The old helper

!macro MYSHELF_REMOVE_SLOT EXT HANDLER
    Push $0
    ReadRegStr $0 HKCU "Software\Classes\${EXT}\ShellEx\${HANDLER}" ""
    ${If} $0 == "${MYSHELF_HELPER}"
        DeleteRegKey HKCU "Software\Classes\${EXT}\ShellEx\${HANDLER}"
        DeleteRegKey /ifempty HKCU "Software\Classes\${EXT}\ShellEx"
        DeleteRegKey /ifempty HKCU "Software\Classes\${EXT}"
    ${EndIf}
    Pop $0
!macroend

!macro MYSHELF_REMOVE_SLOTS EXT
    !insertmacro MYSHELF_REMOVE_SLOT "${EXT}" "${SHELL_THUMBNAIL_HANDLER}"
    !insertmacro MYSHELF_REMOVE_SLOT "${EXT}" "${SHELL_PREVIEW_HANDLER}"
!macroend

!macro MYSHELF_REMOVE_HELPER
    !insertmacro MYSHELF_REMOVE_SLOTS ".epub"
    !insertmacro MYSHELF_REMOVE_SLOTS ".mobi"
    !insertmacro MYSHELF_REMOVE_SLOTS ".azw"
    !insertmacro MYSHELF_REMOVE_SLOTS ".azw3"
    !insertmacro MYSHELF_REMOVE_SLOTS ".kf8"
    !insertmacro MYSHELF_REMOVE_SLOTS ".fb2"
    !insertmacro MYSHELF_REMOVE_SLOTS ".cbz"
    !insertmacro MYSHELF_REMOVE_SLOTS ".cbr"
    !insertmacro MYSHELF_REMOVE_SLOTS ".pdf"
    DeleteRegKey HKCU "Software\Classes\CLSID\${MYSHELF_HELPER}"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\PreviewHandlers" "${MYSHELF_HELPER}"
    DeleteRegValue HKCU "Software\MyShelf" "ExplorerThumbnails"
    DeleteRegKey /ifempty HKCU "Software\MyShelf"
    Delete "$INSTDIR\myshelf_thumbnail.dll"
!macroend

;------------------------------------------------------------------------------ The data of the app

!macro MYSHELF_ASK_ABOUT_DATA
    ${If} $DeleteAppDataCheckboxState = 1
        MessageBox MB_YESNO|MB_ICONEXCLAMATION|MB_DEFBUTTON2 "This deletes your library with all notes, highlights, reading places and backups.$\r$\n$\r$\nIt also deletes the books that MyShelf copied into its own folder. If you removed the original of such a book, it is gone.$\r$\n$\r$\nBooks in your own folders are not touched.$\r$\n$\r$\nDelete all this?" /SD IDNO IDYES +2
        StrCpy $DeleteAppDataCheckboxState 0
    ${EndIf}
!macroend

;------------------------------------------------------------------------------ Called by Tauri

!macro MYSHELF_TELL_WINDOWS
    System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

!macro NSIS_HOOK_PREINSTALL
    !insertmacro MYSHELF_EACH_TYPE MYSHELF_TYPE_BEFORE
!macroend

!macro NSIS_HOOK_POSTINSTALL
    !insertmacro MYSHELF_EACH_TYPE MYSHELF_TYPE_AFTER
    !insertmacro MYSHELF_REMOVE_HELPER
    !insertmacro MYSHELF_TELL_WINDOWS
!macroend

!macro NSIS_HOOK_PREUNINSTALL
    !insertmacro MYSHELF_ASK_ABOUT_DATA
    !insertmacro MYSHELF_EACH_TYPE MYSHELF_TYPE_LEAVING
    !insertmacro MYSHELF_REMOVE_HELPER
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
    !insertmacro MYSHELF_EACH_TYPE MYSHELF_TYPE_LEFT
    !insertmacro MYSHELF_TELL_WINDOWS
!macroend
