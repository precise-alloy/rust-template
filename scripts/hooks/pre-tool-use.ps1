$ErrorActionPreference = 'Stop'

$raw = [Console]::In.ReadToEnd().Trim()

function Write-Allow {
    $allow = @{
        hookSpecificOutput = @{
            hookEventName = 'PreToolUse'
            permissionDecision = 'allow'
        }
    } | ConvertTo-Json -Compress -Depth 4
    Write-Output $allow
    exit 0
}

function Write-Deny {
    param([string] $Reason)
    $response = @{
        hookSpecificOutput = @{
            hookEventName = 'PreToolUse'
            permissionDecision = 'deny'
            permissionDecisionReason = $Reason
        }
    } | ConvertTo-Json -Compress -Depth 4
    Write-Output $response
    exit 0
}

if ([string]::IsNullOrWhiteSpace($raw)) {
    Write-Allow
}

try {
    $data = $raw | ConvertFrom-Json -AsHashtable
}
catch {
    Write-Allow
}

if ($null -eq $data -or $data -isnot [System.Collections.IDictionary]) {
    Write-Allow
}

$toolName = ''
foreach ($key in @('tool_name', 'toolName', 'tool', 'name')) {
    if ($data.Contains($key) -and $null -ne $data[$key]) {
        $toolName = ([string]$data[$key]).ToLowerInvariant()
        break
    }
}

$shellTools = @('', 'bash', 'sh', 'pwsh', 'powershell', 'execute', 'run_in_terminal', 'terminal', 'shell')
if ($toolName -and ($toolName -notin $shellTools)) {
    Write-Allow
}

$toolInput = $data
foreach ($key in @('tool_input', 'toolInput', 'input', 'arguments')) {
    if ($data.Contains($key) -and $null -ne $data[$key]) {
        $toolInput = $data[$key]
        break
    }
}

$command = ''
if ($toolInput -is [System.Collections.IDictionary]) {
    foreach ($key in @('command', 'cmd', 'script')) {
        if ($toolInput.Contains($key) -and $null -ne $toolInput[$key]) {
            $command = [string]$toolInput[$key]
            break
        }
    }
}

if ([string]::IsNullOrWhiteSpace($command)) {
    Write-Allow
}

if ($command -match '\bgit\s+reset\s+--hard\b') {
    Write-Deny 'Blocked destructive command: hard git reset is prohibited by workspace guardrails.'
}
if ($command -match '\bgit\s+push\s+(?:[^\n;]*\s+)?(--force|-f)\b') {
    Write-Deny 'Blocked destructive command: force-pushing is prohibited by workspace guardrails.'
}
if ($command -match '\bgit\s+clean\s+-[a-zA-Z]*f') {
    Write-Deny 'Blocked destructive command: untracked git clean is prohibited by workspace guardrails.'
}
if ($command -match '\bgit\s+(commit|push)\b[^\n;]*--no-verify\b') {
    Write-Deny 'Blocked gate bypass: skipping git hooks is prohibited by workspace guardrails.'
}

Write-Allow
