// Exercise the same installer with local release files before publishing.
using System;
using System.IO;
using System.Linq;

internal static class Check
{
    static void Require(bool ok, string error)
    {
        if (!ok) throw new Exception(error);
    }

    static void ExpectFailure(Action action)
    {
        try { action(); }
        catch (InvalidDataException) { return; }
        throw new Exception("Invalid download accepted.");
    }

    static void Main(string[] args)
    {
        string release = Path.GetFullPath(args[0]);
        string home = Path.GetFullPath(args[1]);
        bool fixture = args.Length == 3 && args[2] == "fixture";
        string manifest = File.ReadAllText(Path.Combine(release, "solvane-manifest.txt"));
        string tag = manifest.Split('\n')[0].Split(' ')[1];
        string mode = "";
        int requests = 0;
        var installer = new Install(home, (message, percent) => {
            Require(percent >= 0 && percent <= 100, "Invalid progress");
        }, path => {
            if (path == "latest/download/solvane-manifest.txt")
            {
                string text = mode == "invalid" ? "invalid" : manifest;
                return new MemoryStream(System.Text.Encoding.ASCII.GetBytes(text));
            }
            Require(path.StartsWith("download/" + tag + "/"), "Wrong release path");
            requests++;
            if (mode == "interrupt" && requests == 2) return new MemoryStream(new byte[5]);
            return File.OpenRead(Path.Combine(release, Path.GetFileName(path)));
        });

        Action<string> verify = dir => {
            if (mode == "broken") throw new InvalidDataException("Failed asset check");
            if (!fixture) Install.Verify(dir);
            else Require(File.ReadAllText(Path.Combine(dir, "solvane.exe")) == "game", "Wrong fixture");
        };
        mode = "invalid";
        ExpectFailure(() => installer.Update(verify));
        mode = "interrupt";
        ExpectFailure(() => installer.Update(verify));
        Require(installer.Current() == null, "Activated incomplete download");
        mode = "";
        requests = 0;
        string original = installer.Update(verify);
        Require(requests == manifest.Trim().Split('\n').Length - 2, "Did not reuse completed download");
        Require(Directory.Exists(original) && installer.Current() == original, "Missing install");
        requests = 0;
        Require(installer.Update(verify) == original && requests == 0, "Unnecessary re-download");
        if (fixture)
        {
            manifest = manifest.Replace(tag, "windows-1.0.2");
            tag = "windows-1.0.2";
            mode = "broken";
            ExpectFailure(() => installer.Update(verify));
            Require(installer.Current() == original && Directory.Exists(original), "Lost working version");
            string cached = Directory.GetFiles(Path.Combine(home, "packages"), "*.svpack").First();
            File.WriteAllText(cached, "broken");
            mode = "";
            string next = installer.Update(verify);
            Require(next != original && requests == 1 && installer.Current() == next, "Bad cache recovery");
            ExpectFailure(() => Install.Extract(Path.Combine(release, "escape.zip"), home, 1));
        }
        Console.WriteLine("Verified clean install, interrupted transfer, package reuse and relaunch.");
    }
}
