// Windows 10/11 include .NET Framework. No external runtime or installer.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;

internal sealed class Install
{
    const string Releases = "https://github.com/ArndRosemeier/Solvane/releases/";
    const string Manifest = "solvane-manifest.txt";
    const string Game = "solvane.exe";
    readonly string home;
    readonly Action<string, int> report;
    readonly Func<string, Stream> fetch;

    internal Install(string home, Action<string, int> report, Func<string, Stream> fetch)
    {
        this.home = home;
        this.report = report;
        this.fetch = fetch;
    }

    internal static Stream Download(string path)
    {
        var request = (HttpWebRequest)WebRequest.Create(Releases + path);
        request.UserAgent = "SolvaneLauncher/1";
        request.Timeout = path.StartsWith("latest/") ? 10000 : 30000;
        request.ReadWriteTimeout = 30000;
        var response = (HttpWebResponse)request.GetResponse();
        if (response.ResponseUri.Scheme != Uri.UriSchemeHttps || response.StatusCode != HttpStatusCode.OK)
        {
            response.Close();
            throw new InvalidDataException("Unexpected response from GitHub.");
        }
        return response.GetResponseStream();
    }

    sealed class Pack
    {
        internal readonly string Hash;
        internal readonly long Size, Expanded;
        internal string FileName { get { return Hash + ".svpack"; } }

        internal Pack(string line)
        {
            string[] fields = line.Split(' ');
            if (fields.Length != 3 || !Regex.IsMatch(fields[0], @"\A[a-f0-9]{64}\z")
                || !long.TryParse(fields[1], NumberStyles.None, CultureInfo.InvariantCulture, out Size)
                || !long.TryParse(fields[2], NumberStyles.None, CultureInfo.InvariantCulture, out Expanded)
                || Size <= 0 || Size > (512L << 20) || Expanded <= 0 || Expanded > (512L << 20))
                throw new InvalidDataException("Invalid Solvane package details.");
            Hash = fields[0];
        }
    }

    static string Digest(Stream stream)
    {
        using (var sha = SHA256.Create())
            return BitConverter.ToString(sha.ComputeHash(stream)).Replace("-", "").ToLowerInvariant();
    }

    static bool ValidId(string id) { return Regex.IsMatch(id, @"\A[a-f0-9]{64}\z"); }

    internal string Current()
    {
        string pointer = Path.Combine(home, "current");
        if (!File.Exists(pointer)) return null;
        string id = File.ReadAllText(pointer);
        if (!ValidId(id)) throw new InvalidDataException("Damaged installation record.");
        string dir = Path.Combine(home, id);
        return File.Exists(Path.Combine(dir, Game)) ? dir : null;
    }

    internal static ProcessStartInfo Command(string dir, string args)
    {
        return new ProcessStartInfo(Path.Combine(dir, Game), args) {
            WorkingDirectory = dir, UseShellExecute = false, CreateNoWindow = true
        };
    }

    internal static void Verify(string dir)
    {
        var info = Command(dir, "--check-install");
        info.EnvironmentVariables["SOLVANE_MUTE"] = "1";
        info.RedirectStandardError = true;
        using (var process = Process.Start(info))
        {
            string errors = process.StandardError.ReadToEnd();
            process.WaitForExit();
            if (process.ExitCode != 0)
                throw new InvalidDataException("Game files failed verification (" + process.ExitCode + "). " + errors);
        }
    }

    internal string Update(Action<string> verify)
    {
        report("Checking for updates…", 0);
        string previous = Current();
        var raw = new MemoryStream();
        using (Stream input = fetch("latest/download/" + Manifest))
        {
            var buf = new byte[4096];
            int n;
            while ((n = input.Read(buf, 0, buf.Length)) > 0) {
                if (raw.Length + n > 32768) throw new InvalidDataException("Update list too large.");
                raw.Write(buf, 0, n);
            }
        }
        string[] lines = Encoding.ASCII.GetString(raw.ToArray()).TrimEnd('\n').Split('\n');
        if (lines.Length < 2 || lines.Length > 129 ||
            !Regex.IsMatch(lines[0], @"\ASolvane-1 windows-[0-9]+\.[0-9]+\.[0-9]+\z"))
            throw new InvalidDataException("Unexpected release format. Download the latest launcher.");
        string tag = lines[0].Split(' ')[1];
        var packs = lines.Skip(1).Select(line => new Pack(line)).ToList();
        raw.Position = 0;
        string id = Digest(raw);
        string dir = Path.Combine(home, id);
        // Builds that an earlier run could not remove (a virus scanner still held
        // a file) go now; one that still cannot is left for the next launch.
        RetireAllBut(previous);
        if (dir == previous) return previous;

        string cache = Path.Combine(home, "packages");
        Directory.CreateDirectory(cache);
        // The new build is unpacked where it will stay. It is never renamed:
        // Windows refuses to move a folder while any program (a virus scanner
        // looking at the freshly started game, the search indexer) has one of
        // its files open, and that cannot be waited out reliably.
        Retry(Patience, () => { if (Directory.Exists(dir)) Directory.Delete(dir, true); });
        foreach (string partial in Directory.GetFiles(cache, "*.svpack.part"))
            if (ValidId(Path.GetFileNameWithoutExtension(Path.GetFileNameWithoutExtension(partial))))
                Retry(Patience, () => File.Delete(partial));
        long total = packs.Sum(p => p.Size);
        long done = 0;
        long required = packs.Sum(p => p.Expanded + (File.Exists(Path.Combine(cache, p.FileName)) ? 0 : p.Size));
        if (new DriveInfo(Path.GetPathRoot(home)).AvailableFreeSpace < required)
            throw new IOException("Free at least " + Math.Ceiling(required / 1e9) + " GB on the game drive and try again.");

        // Only a fully verified directory becomes current. A failed transfer keeps
        // earlier packs, so restarting never requires downloading them all again.
        Directory.CreateDirectory(dir);
        foreach (var pack in packs)
        {
            string file = Path.Combine(cache, pack.FileName);
            if (File.Exists(file) && !ValidFile(file, pack)) File.Delete(file);
            if (!File.Exists(file))
            {
                string part = file + ".part";
                using (Stream input = fetch("download/" + tag + "/" + pack.FileName))
                using (var output = File.Create(part))
                {
                    byte[] buf = new byte[131072];
                    int n, last = -1;
                    while ((n = input.Read(buf, 0, buf.Length)) != 0)
                    {
                        if (output.Length + n > pack.Size) throw new InvalidDataException("Package too large.");
                        output.Write(buf, 0, n);
                        int mb = (int)((done + output.Length) / 1000000);
                        if (mb != last) {
                            report(String.Format("Downloading Solvane   {0:N0} / {1:N0} MB", mb, total / 1000000),
                                   (int)((done + output.Length) * 95 / total));
                            last = mb;
                        }
                    }
                }
                if (!ValidFile(part, pack)) {
                    File.Delete(part);
                    throw new InvalidDataException("Download incomplete or damaged. Please try again.");
                }
                File.Move(part, file);
            }
            done += pack.Size;
            report("Installing game files…", (int)(done * 95 / total));
            Extract(file, dir, pack.Expanded);
        }
        report("Checking game files…", 97);
        verify(dir);
        string pointer = Path.Combine(home, "current");
        Retry(Patience, () => {
            File.WriteAllText(pointer + ".new", id);
            if (File.Exists(pointer)) File.Replace(pointer + ".new", pointer, null);
            else File.Move(pointer + ".new", pointer);
        });

        // Only retire managed builds and obsolete cached packages. The game is
        // installed now: what cannot be removed yet is removed on a later launch.
        RetireAllBut(dir);
        foreach (string file in Directory.GetFiles(cache, "*.svpack"))
            if (ValidId(Path.GetFileNameWithoutExtension(file)) && !packs.Any(p => p.FileName == Path.GetFileName(file)))
                Tidy(() => File.Delete(file));
        return dir;
    }

    // Attempts when a step must succeed, and when it may wait for a later launch.
    const int Patience = 12, Brief = 3;

    // Windows reports a file that another program holds open as access denied
    // (or "in use"); such holds are usually gone within a few seconds.
    static void Retry(int attempts, Action step)
    {
        for (int attempt = 1; ; attempt++)
        {
            try { step(); return; }
            catch (IOException) { if (attempt >= attempts) throw; }
            catch (UnauthorizedAccessException) { if (attempt >= attempts) throw; }
            Thread.Sleep(250 * attempt);
        }
    }

    static void Tidy(Action step)
    {
        try { Retry(Brief, step); }
        catch (IOException) { }
        catch (UnauthorizedAccessException) { }
    }

    // Every managed build except `keep`, and the staging folder of earlier launchers.
    void RetireAllBut(string keep)
    {
        foreach (string old in Directory.GetDirectories(home))
        {
            string name = Path.GetFileName(old);
            if ((ValidId(name) || name == "installing") && (keep == null || name != Path.GetFileName(keep)))
                Tidy(() => Directory.Delete(old, true));
        }
    }

    static bool ValidFile(string file, Pack pack)
    {
        using (var f = File.OpenRead(file)) return f.Length == pack.Size && Digest(f) == pack.Hash;
    }

    internal static void Extract(string file, string stage, long remaining)
    {
        using (var zip = ZipFile.OpenRead(file))
        foreach (var entry in zip.Entries)
        {
            string name = entry.FullName;
            if (Path.IsPathRooted(name) || name.Contains("\\") || name.Contains(":") ||
                name.Split('/').Any(s => s.Length == 0 || s.EndsWith(".") || s.EndsWith(" ")) ||
                entry.Length > remaining)
                throw new InvalidDataException("Invalid game file path or size.");
            string path = Path.Combine(stage, name);
            Directory.CreateDirectory(Path.GetDirectoryName(path));
            using (var output = new FileStream(path, FileMode.CreateNew, FileAccess.Write))
            using (var input = entry.Open())
            {
                var buf = new byte[65536];
                int n;
                while ((n = input.Read(buf, 0, buf.Length)) != 0)
                {
                    if (output.Length + n > entry.Length) throw new InvalidDataException("Invalid game file length.");
                    output.Write(buf, 0, n);
                }
                if (output.Length != entry.Length) throw new InvalidDataException("Incomplete game file.");
            }
            remaining -= entry.Length;
        }
        if (remaining != 0) throw new InvalidDataException("Incomplete package.");
    }
}
