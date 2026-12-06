# 核对 docs/reference/mcp-tools.md 的工具清单与 cyclaw-mcp 的 tools() 注册是否一致。
# 用法：powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\check-mcp-tools-doc.ps1
# 退出码：0 = 完全一致；1 = 存在差异。

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$sourceFile = Join-Path $repoRoot "crates/cyclaw-mcp/src/lib.rs"
$docFile = Join-Path $repoRoot "docs/reference/mcp-tools.md"

if (-not (Test-Path $sourceFile) -or -not (Test-Path $docFile)) {
    Write-Error "找不到源文件：crates/cyclaw-mcp/src/lib.rs 或 docs/reference/mcp-tools.md"
    exit 1
}

$source = Get-Content $sourceFile -Raw -Encoding UTF8
$doc = Get-Content $docFile -Raw -Encoding UTF8

# 用花括号匹配精确提取 tools(&self) 函数体，避免误抓 doctor 检查项与 resource 名。
$start = $source.IndexOf("fn tools(&self)")
if ($start -lt 0) {
    Write-Error "未在 lib.rs 中找到 fn tools(&self)"
    exit 1
}
$depth = 0
$started = $false
$end = $start
for ($i = $start; $i -lt $source.Length; $i++) {
    $ch = $source[$i]
    if ($ch -eq '{') {
        $depth++
        $started = $true
    } elseif ($ch -eq '}') {
        $depth--
        if ($started -and $depth -eq 0) {
            $end = $i
            break
        }
    }
}
$body = $source.Substring($start, $end - $start)

# 提取字面量工具名 + fact_operation_tool 生成的工具名。
$literal = [regex]::Matches($body, '"name":\s?"([a-z_]+)"') | ForEach-Object { $_.Groups[1].Value }
$generated = [regex]::Matches($body, 'fact_operation_tool\("([a-z_]+)"') | ForEach-Object { $_.Groups[1].Value }
$codeTools = @($literal + $generated | Sort-Object -Unique)

# 文档中所有反引号包裹的 snake_case 标识符。
$docIds = [regex]::Matches($doc, '`([a-z_]{4,})`') | ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique

# 已核实的非工具标识符（权限开关 / 策略名），允许出现在文档中。
$nonToolIdentifiers = @("allow_docs_apply", "auto")

$missingInDoc = @($codeTools | Where-Object { $_ -notin $docIds })
$notInCode = @($docIds | Where-Object { $_ -notin $codeTools -and $_ -notin $nonToolIdentifiers })

Write-Host "代码注册工具数：$($codeTools.Count)"
Write-Host "文档覆盖工具数：$(@($codeTools | Where-Object { $_ -in $docIds }).Count)"
Write-Host "文档有但代码无（非工具名）：$($notInCode.Count)"
Write-Host "代码有但文档无：$($missingInDoc.Count)"

if ($missingInDoc.Count -gt 0) {
    Write-Host "  缺失：`n    $($missingInDoc -join "`n    `")"
}
if ($notInCode.Count -gt 0) {
    Write-Host "  文档额外：`n    $($notInCode -join "`n    `")"
}

if ($missingInDoc.Count -gt 0 -or $notInCode.Count -gt 0) {
    Write-Error "MCP 工具清单与代码不一致"
    exit 1
}

Write-Host "MCP 工具清单与代码完全一致。"
exit 0
