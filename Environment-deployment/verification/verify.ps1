$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$runId = [guid]::NewGuid().ToString('N').Substring(0, 12)
$stamp = [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssZ')
$runDir = Join-Path (Join-Path $PSScriptRoot 'runs') "$stamp-$runId"
New-Item -ItemType Directory -Path $runDir -Force | Out-Null
$report = Join-Path $runDir 'report.md'
$riscvTag = "proj20-verification-riscv64:${runId}"
$riscvTagged = $false

function Write-Report {
    param([string[]] $Lines)
    Add-Content -LiteralPath $report -Value $Lines -Encoding UTF8
}

function Invoke-DockerStep {
    param(
        [string] $Name,
        [string[]] $Arguments,
        [switch] $IncludeOutput,
        [switch] $AllowFailure
    )

    $log = Join-Path $runDir "$Name.log"
    $displayArguments = foreach ($argument in $Arguments) {
        if ($argument -match '[\s;&]') { "'" + $argument.Replace("'", "''") + "'" }
        else { $argument }
    }
    Write-Report @("## $Name", '', ('    docker ' + ($displayArguments -join ' ')), '')
    Write-Host "Running $Name"

    # PowerShell 5.1 can wrap native stderr as ErrorRecord objects.
    $ErrorActionPreference = 'Continue'
    $PSNativeCommandUseErrorActionPreference = $false
    & docker @Arguments 2>&1 | ForEach-Object {
        if ($_ -is [System.Management.Automation.ErrorRecord]) { [string] $_.Exception.Message }
        else { [string] $_ }
    } |
        Out-File -LiteralPath $log -Encoding UTF8 -ErrorAction Stop
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    Write-Report @("Exit code $code. [Full log]($Name.log)", '')
    if ($IncludeOutput) {
        Write-Report @('~~~text')
        Get-Content -LiteralPath $log -Encoding UTF8 | Add-Content -LiteralPath $report -Encoding UTF8
        Write-Report @('~~~', '')
    }

    if ($code -ne 0 -and !$AllowFailure) {
        throw "$Name failed with exit code $code. See $log"
    }
    return $code
}

function Build-Image {
    param([string] $Name, [string] $Context, [string[]] $Options = @())

    $idFile = Join-Path $runDir "$Name.iid"
    $null = Invoke-DockerStep "build-$Name" (@('build', '--progress=plain', '--iidfile', $idFile) + $Options + $Context)
    $imageId = (Get-Content -LiteralPath $idFile -Raw).Trim()
    Write-Report @("Image ID ($Name) $imageId", '')
    return $imageId
}

$failed = $false
Push-Location -LiteralPath $projectRoot
try {
    $revision = 'unavailable (ZIP or no Git)'
    if ((Test-Path -LiteralPath '.git') -and (Get-Command git -ErrorAction SilentlyContinue)) {
        $revision = git rev-parse HEAD
        if ($LASTEXITCODE -ne 0) { throw 'Could not read the project Git commit.' }
        $dirty = @(git status --porcelain)
        if ($LASTEXITCODE -ne 0) { throw 'Could not read the working tree status.' }
        if ($dirty.Count -gt 0) { $revision += ' (working tree has changes)' }
    }
    Write-Report @('# Deployment verification', '', "Run $stamp UTC", '', "Project Git commit $revision", '',
        'Required upstream commit d6330a6db1f81c8c1cfba5ec3db9923199398f24', '')
    if (!(Get-Command docker -ErrorAction SilentlyContinue)) { throw 'Docker CLI is unavailable.' }
    $null = Invoke-DockerStep 'docker-version' @('version') -IncludeOutput

    $rust = Build-Image 'rust' 'Environment-deployment/Rust'
    $null = Invoke-DockerStep 'rust-versions' @('run','--rm','--network','none',$rust,'sh','-ec',
        'rustc --version && cargo --version && rustfmt --version && cargo clippy --version') -IncludeOutput
    $null = Invoke-DockerStep 'rust-smoke' @('run','--rm','--network','none',$rust) -IncludeOutput

    $riscv = Build-Image 'riscv64' 'Environment-deployment/RISC-V64' @('--tag',$riscvTag)
    $riscvTagged = $true
    $null = Invoke-DockerStep 'riscv64-versions' @('run','--rm','--network','none',$riscv,'sh','-ec',
        'rustup target list --installed && rust-objcopy --version && riscv64-unknown-elf-readelf --version') -IncludeOutput
    $null = Invoke-DockerStep 'riscv64-smoke' @('run','--rm','--network','none',$riscv) -IncludeOutput

    $qemu = Build-Image 'qemu' 'Environment-deployment/QEMU'
    $null = Invoke-DockerStep 'qemu-smoke' @('run','--rm','--network','none',$qemu) -IncludeOutput

    $chapters = Build-Image 'chapters' 'Environment-deployment/verification' @('--build-arg',"RISCV_IMAGE=$riscvTag")
    $null = Invoke-DockerStep 'chapter-versions' @('run','--rm','--network','none',$chapters,'sh','-ec',
        'git rev-parse HEAD && rustc --version && cargo --version && qemu-system-riscv64 --version && tg-rcore-tutorial-checker --version') -IncludeOutput
    foreach ($chapter in 1, 2) {
        $code = Invoke-DockerStep "ch$chapter" @('run','--rm','--workdir',"/baseline/tg-rcore-tutorial-ch$chapter",
            $chapters,'env','-u','CARGO_TARGET_DIR','timeout','--kill-after=5s','300s','bash','test.sh') -AllowFailure
        if ($code -ne 0) { $failed = $true }
    }
} catch {
    Write-Report @('## Error', '', $_.Exception.Message, '')
    $failed = $true
} finally {
    if ($riscvTagged) {
        $null = Invoke-DockerStep 'remove-temporary-tag' @('image','rm',$riscvTag) -AllowFailure
    }
    Pop-Location
}
$status = if ($failed) { 'FAIL' } else { 'PASS' }
Write-Report @('## Result', '', $status)
Write-Host "$status. Report $report"
if ($failed) { exit 1 }
