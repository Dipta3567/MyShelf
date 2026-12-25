; Runs the real installer hooks on made-up file types. Started by check_hooks.sh, which passes HOOKS,
; TAURI (Tauri's FileAssociation.nsh) and OUT. Writes only below the names "myshelftest...".
Unicode true
Name "MyShelf hooks test"
OutFile "${OUT}\hooks-test.exe"
RequestExecutionLevel user
SilentInstall silent
Var DeleteAppDataCheckboxState
!include "${TAURI}"
!include "${HOOKS}"

!define NEW "myshelftestnew"      ; a type that no program has
!define TAKEN "myshelftesttaken"  ; a type of another program
!define TEXT "myshelftesttext"    ; a type that MyShelf never takes
!define HELD "myshelftestheld"    ; an older version took it from another program
!define TWICE "myshelftesttwice"  ; and one where it remembered itself

!macro EXPECT KEY NAME VALUE TEXT
    ReadRegStr $1 HKCU "Software\Classes\${KEY}" "${NAME}"
    ${If} $1 == `${VALUE}`
        FileWrite $9 "ok      ${TEXT}$\r$\n"
    ${Else}
        FileWrite $9 `FAILED  ${TEXT}: '$1' instead of '${VALUE}'$\r$\n`
    ${EndIf}
!macroend
!macro EACH DO
    !insertmacro ${DO} "${NEW}" "${NEW} class" 1
    !insertmacro ${DO} "${TAKEN}" "${TAKEN} class" 1
    !insertmacro ${DO} "${TEXT}" "${TEXT} class" 0
    !insertmacro ${DO} "${HELD}" "${HELD} class" 1
    !insertmacro ${DO} "${TWICE}" "${TWICE} class" 1
!macroend
!macro TAURI_IN EXT CLASS MAY_OWN
    !insertmacro APP_ASSOCIATE "${EXT}" "${CLASS}" "A file" "$INSTDIR\myshelf.exe,0" "Open" "$INSTDIR\myshelf.exe $\"%1$\""
!macroend
!macro TAURI_OUT EXT CLASS MAY_OWN
    !insertmacro APP_UNASSOCIATE "${EXT}" "${CLASS}"
!macroend
!macro CLEAR EXT CLASS MAY_OWN
    DeleteRegKey HKCU "Software\Classes\.${EXT}"
    DeleteRegKey HKCU "Software\Classes\${CLASS}"
!macroend

Section
    SetShellVarContext current
    StrCpy $INSTDIR "${OUT}\a folder"
    CreateDirectory "$INSTDIR"
    FileOpen $9 "${OUT}\hooks-test.log" w
    !insertmacro EACH CLEAR
    WriteRegStr HKCU "Software\Classes\.${TAKEN}" "" "other.program"
    WriteRegStr HKCU "Software\Classes\.${HELD}" "" "${HELD} class"
    WriteRegStr HKCU "Software\Classes\.${HELD}" "${HELD} class_backup" "other.program"
    WriteRegStr HKCU "Software\Classes\.${TWICE}" "" "${TWICE} class"
    WriteRegStr HKCU "Software\Classes\.${TWICE}" "${TWICE} class_backup" "${TWICE} class"
    ; The old helper in one type, the helper of another program in the next one, and its file.
    WriteRegStr HKCU "Software\Classes\.${NEW}\ShellEx\${SHELL_PREVIEW_HANDLER}" "" "${MYSHELF_HELPER}"
    WriteRegStr HKCU "Software\Classes\.${TAKEN}\ShellEx\${SHELL_PREVIEW_HANDLER}" "" "{other}"
    FileOpen $8 "$INSTDIR\myshelf_thumbnail.dll" w
    FileClose $8

    ; Install twice.
    !insertmacro EACH MYSHELF_TYPE_BEFORE
    !insertmacro EACH TAURI_IN
    !insertmacro EACH MYSHELF_TYPE_AFTER
    !insertmacro EACH MYSHELF_TYPE_BEFORE
    !insertmacro EACH TAURI_IN
    !insertmacro EACH MYSHELF_TYPE_AFTER
    !insertmacro MYSHELF_REMOVE_SLOTS ".${NEW}"
    !insertmacro MYSHELF_REMOVE_SLOTS ".${TAKEN}"
    !insertmacro MYSHELF_REMOVE_HELPER
    !insertmacro EXPECT ".${NEW}" "" "${NEW} class" "a type without a program opens with MyShelf"
    !insertmacro EXPECT ".${TAKEN}" "" "other.program" "a type of another program stays with it"
    !insertmacro EXPECT ".${HELD}" "" "other.program" "a type that an older version took goes back"
    !insertmacro EXPECT ".${TEXT}" "" "" "text files are never taken"
    !insertmacro EXPECT "${NEW} class\shell\open\command" "" '"$INSTDIR\myshelf.exe" "%1"' "the path of the program has quotes"
    !insertmacro EXPECT ".${NEW}\ShellEx\${SHELL_PREVIEW_HANDLER}" "" "" "the old helper is gone"
    !insertmacro EXPECT ".${TAKEN}\ShellEx\${SHELL_PREVIEW_HANDLER}" "" "{other}" "the helper of another program stays"
    ${If} ${FileExists} "$INSTDIR\myshelf_thumbnail.dll"
        FileWrite $9 "FAILED  the file of the old helper is still there$\r$\n"
    ${Else}
        FileWrite $9 "ok      the file of the old helper is gone$\r$\n"
    ${EndIf}

    ; Uninstall. Another program has become the default for one type since.
    WriteRegStr HKCU "Software\Classes\.${TWICE}" "" "newer.program"
    !insertmacro EACH MYSHELF_TYPE_LEAVING
    !insertmacro EACH TAURI_OUT
    !insertmacro EACH MYSHELF_TYPE_LEFT
    !insertmacro EXPECT ".${TAKEN}" "" "other.program" "after uninstalling: the other program stays"
    !insertmacro EXPECT ".${HELD}" "" "other.program" "after uninstalling: also here"
    !insertmacro EXPECT ".${TWICE}" "" "newer.program" "after uninstalling: a newer choice stays"
    ClearErrors
    EnumRegValue $1 HKCU "Software\Classes\.${NEW}" 0
    ${If} ${Errors}
        FileWrite $9 "ok      after uninstalling: nothing is left$\r$\n"
    ${Else}
        FileWrite $9 "FAILED  after uninstalling: '$1' is left$\r$\n"
    ${EndIf}

    ; The box "Delete the application data" with nobody there to answer means no.
    StrCpy $DeleteAppDataCheckboxState 1
    !insertmacro MYSHELF_ASK_ABOUT_DATA
    ${If} $DeleteAppDataCheckboxState = 0
        FileWrite $9 "ok      the data stays without a clear yes$\r$\n"
    ${Else}
        FileWrite $9 "FAILED  the data would be deleted$\r$\n"
    ${EndIf}
    !insertmacro EACH CLEAR
    FileClose $9
SectionEnd
