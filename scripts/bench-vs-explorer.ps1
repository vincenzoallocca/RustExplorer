# Opens the same folders in RustExplorer and in File Explorer and times, from outside and the same
# way for both (UI Automation), how long after the start the window shows and how long until its
# status bar counts every file. Windows open and close on screen while it runs.
#
#   powershell -File scripts\bench-vs-explorer.ps1 -Exe target\release\rust-explorer.exe
#
# The test folders (1 KB text files) are made once under -Root, which should be outside the user
# profile. RustExplorer runs as a screenshot run (--screenshot): its own process each time (a cold
# start, while File Explorer's process is already running), a throw-away layout, no tray, no updates.
param(
    [Parameter(Mandatory)][string]$Exe,
    [string]$Root = "D:\rx-bench",
    [int[]]$Sizes = @(1000, 10000, 50000),
    [int]$Runs = 5,
    [string]$Out = "bench-results.csv"
)
$ErrorActionPreference = "Stop"
$Exe = (Resolve-Path $Exe).Path

$bytes = [byte[]](1..1024 | ForEach-Object { 65 + ($_ % 26) })
foreach ($n in $Sizes) {
    $d = Join-Path $Root "bench-$n"
    if ((Test-Path $d) -and (Get-ChildItem $d).Count -eq $n) { continue }
    New-Item -ItemType Directory -Force $d | Out-Null
    for ($i = 1; $i -le $n; $i++) { [IO.File]::WriteAllBytes((Join-Path $d ("file-{0:D5}.txt" -f $i)), $bytes) }
}

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -ReferencedAssemblies UIAutomationClient, UIAutomationTypes, WindowsBase -TypeDefinition @"
using System;
using System.Diagnostics;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading;
using System.Windows.Automation;

public static class Probe {
    static readonly TimeSpan Limit = TimeSpan.FromSeconds(120);

    // "10.000 elementi", "10,000 items", "Files: 10000": the number with its thousands separators taken out
    static bool Counts(string text, int n) {
        string plain = Regex.Replace(text ?? "", @"(?<=\d)[.,\u00A0\u202F' ](?=\d{3}\b)", "");
        return Regex.IsMatch(plain, @"(?<!\d)" + n + @"(?!\d)");
    }

    // only texts with `label` in them: the folder's own name ("bench-1000") has the number too
    static bool AnyNameCounts(AutomationElement scope, int n, string label) {
        var cache = new CacheRequest();
        cache.Add(AutomationElement.NameProperty);
        cache.AutomationElementMode = AutomationElementMode.None;
        using (cache.Activate()) {
            foreach (AutomationElement e in scope.FindAll(TreeScope.Subtree, Condition.TrueCondition)) {
                string s = (string)e.GetCachedPropertyValue(AutomationElement.NameProperty);
                if (s != null && s.Contains(label) && Counts(s.Substring(s.IndexOf(label)), n)) return true;
            }
        }
        return false;
    }

    static AutomationElement Top(Func<AutomationElement, bool> match) {
        foreach (AutomationElement w in AutomationElement.RootElement.FindAll(TreeScope.Children, Condition.TrueCondition))
            try { if (match(w)) return w; } catch (ElementNotAvailableException) { }
        return null;
    }

    static void Check(Stopwatch sw, string what) {
        if (sw.Elapsed > Limit) throw new TimeoutException(what);
        Thread.Sleep(5);
    }

    // { window shown, every file counted } in ms after the start
    public static double[] RustExplorer(string exe, string dir, int n) {
        string shot = System.IO.Path.Combine(System.IO.Path.GetTempPath(), "rx-bench-shot.png");
        var sw = Stopwatch.StartNew();
        var p = Process.Start(exe, "--screenshot \"" + shot + "\" --shot-after 600000 --visible --no-network \"" + dir + "\"");
        try {
            AutomationElement win;
            // the main window, not the process's 16x16 helper windows
            while ((win = Top(w => w.Current.ProcessId == p.Id && w.Current.Name.Contains("RustExplorer") && w.Current.BoundingRectangle.Width > 200)) == null) Check(sw, "window");
            double shown = sw.Elapsed.TotalMilliseconds;
            while (!AnyNameCounts(win, n, "Files:")) Check(sw, "list");
            return new[] { shown, sw.Elapsed.TotalMilliseconds };
        } finally {
            try { p.Kill(); p.WaitForExit(5000); } catch { }
            // the run's throw-away layout (main.rs: rustexplorer-zrzut-<pid>)
            try { System.IO.Directory.Delete(System.IO.Path.Combine(System.IO.Path.GetTempPath(), "rustexplorer-zrzut-" + p.Id), true); } catch { }
        }
    }

    public static double[] Explorer(string dir, int n) {
        string name = System.IO.Path.GetFileName(dir);
        Func<AutomationElement, bool> mine = w => w.Current.ClassName == "CabinetWClass" && w.Current.Name.StartsWith(name);
        AutomationElement old;
        while ((old = Top(mine)) != null) { Close(old); Thread.Sleep(300); }
        var before = new System.Collections.Generic.HashSet<int>(Process.GetProcessesByName("explorer").Select(x => x.Id));
        var sw = Stopwatch.StartNew();
        Process.Start("explorer.exe", "\"" + dir + "\"");
        AutomationElement win;
        while ((win = Top(mine)) == null) Check(sw, "window");
        double shown = sw.Elapsed.TotalMilliseconds;
        try {
            AutomationElement bar;
            while ((bar = win.FindFirst(TreeScope.Descendants, new PropertyCondition(AutomationElement.ControlTypeProperty, ControlType.StatusBar))) == null) Check(sw, "status bar");
            while (!AnyNameCounts(bar, n, "")) Check(sw, "list");
            return new[] { shown, sw.Elapsed.TotalMilliseconds };
        } finally {
            int host = -1;
            try { host = win.Current.ProcessId; } catch { }
            Close(win);
            // the window gets an explorer.exe of its own (/factory), which stays after the window
            // closes: 24 runs left ~400 MB behind. Only that process, never the shell's (there before)
            if (host > 0 && !before.Contains(host)) {
                try { var p = Process.GetProcessById(host); if (!p.WaitForExit(1000)) p.Kill(); } catch { }
            }
        }
    }

    static void Close(AutomationElement w) {
        try { ((WindowPattern)w.GetCurrentPattern(WindowPattern.Pattern)).Close(); } catch { }
    }

    public static void WarmUp() { Top(w => false); }
}
"@

[Probe]::WarmUp()
$rows = foreach ($n in $Sizes) {
    $dir = Join-Path $Root "bench-$n"
    # one run of each first, not counted: the folder is then in the disk cache for both
    [void][Probe]::RustExplorer($Exe, $dir, $n); Start-Sleep -Milliseconds 500
    [void][Probe]::Explorer($dir, $n); Start-Sleep -Milliseconds 500
    for ($r = 1; $r -le $Runs; $r++) {
        # alternated, so neither always runs right after the other
        foreach ($app in "RustExplorer", "Explorer") {
            $t = if ($app -eq "RustExplorer") { [Probe]::RustExplorer($Exe, $dir, $n) } else { [Probe]::Explorer($dir, $n) }
            [pscustomobject]@{ App = $app; Files = $n; Run = $r; WindowMs = [math]::Round($t[0]); ListedMs = [math]::Round($t[1]) }
            Start-Sleep -Milliseconds 500
        }
    }
}
$rows | Export-Csv -NoTypeInformation -Path $Out
$rows | Group-Object App, Files | ForEach-Object {
    $w = $_.Group.WindowMs | Sort-Object; $l = $_.Group.ListedMs | Sort-Object
    [pscustomobject]@{ App = $_.Group[0].App; Files = $_.Group[0].Files; WindowMedianMs = $w[[int][math]::Floor($w.Count / 2)]; ListedMedianMs = $l[[int][math]::Floor($l.Count / 2)]; ListedMin = $l[0]; ListedMax = $l[-1] }
} | Format-Table -AutoSize
