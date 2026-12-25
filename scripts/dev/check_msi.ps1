# Reads the tables of the MSI, without installing it: for one person only, no file type taken over, no helper.
#   powershell -ExecutionPolicy Bypass -File scripts\dev\check_msi.ps1 <MyShelf.msi>
param([Parameter(Mandatory)][string]$Msi)
$installer = New-Object -ComObject WindowsInstaller.Installer
$database = $installer.OpenDatabase((Resolve-Path $Msi).Path, 0)
function Get-Row([string]$Table, [int]$Columns) {
    if ($database.TablePersistent($Table) -ne 1) { return }
    $view = $database.OpenView("SELECT * FROM ``$Table``"); [void]$view.Execute()
    while ($record = $view.Fetch()) { , @(1..$Columns | ForEach-Object { $record.StringData($_) }) }
}
$bad = @()
$properties = @{}; Get-Row 'Property' 2 | ForEach-Object { $properties[$_[0]] = $_[1] }
if ($properties['ALLUSERS'] -eq '1') { $bad += 'installs for all users' }
$registry = @(Get-Row 'Registry' 6)
foreach ($row in $registry) {
    # Root 1 is the part of the registry that belongs to one person, 0 is the same for file types.
    if ($row[1] -notin '0', '1') { $bad += "writes outside the person's own registry: $($row -join ' ')" }
    if ($row[2] -match '^(Software\\Classes\\)?\.\w+$') { $bad += "takes a file type over: $($row[2])" }
}
foreach ($table in 'Extension', 'ProgId', 'Class') { $found = @(Get-Row $table 1); if ($found.Count) { $bad += "$table has $($found.Count) entries" } }
$files = @(Get-Row 'File' 3 | ForEach-Object { $_[2] })
if ($files -match 'thumbnail|\.dll') { $bad += "helper: $files" }
$with = @($registry | Where-Object { $_[2] -like '*OpenWithProgids' })
"files: $($files -join ', ')"
"under `"Open with`": $($with.Count) types"
if ($with.Count -ne 10) { $bad += 'expected 10 types' }
if ($bad) { $bad | ForEach-Object { "FAILED $_" }; exit 1 }
'ok     nothing is taken over, only for one person'
