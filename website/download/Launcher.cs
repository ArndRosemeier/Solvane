using System;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Net;
using System.Threading.Tasks;
using System.Windows.Forms;

internal sealed class Launcher : Form
{
    readonly Label status = new Label();
    readonly ProgressBar progress = new ProgressBar();
    readonly string home;

    [STAThread]
    static void Main()
    {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12;
        try
        {
            if (!Environment.Is64BitOperatingSystem)
                throw new PlatformNotSupportedException("Solvane needs 64-bit Windows.");
            string local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            if (String.IsNullOrEmpty(local)) throw new IOException("Windows could not locate your user folder.");
            string home = Path.Combine(local, "SolvaneAlpha", "Player");
            Directory.CreateDirectory(home);
            using (var guard = new FileStream(Path.Combine(home, "launch.lock"), FileMode.OpenOrCreate,
                                               FileAccess.Write, FileShare.None))
                Application.Run(new Launcher(home));
        }
        catch (Exception e) { ShowError(e); }
    }

    static void ShowError(Exception e)
    {
        MessageBox.Show(e.Message + "\n\nOpen Play-Solvane.exe again to retry.",
                        "Solvane could not start", MessageBoxButtons.OK, MessageBoxIcon.Error);
    }

    Launcher(string home)
    {
        this.home = home;
        Text = "Solvane Alpha";
        Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        Font = new Font("Segoe UI", 11);
        AutoScaleMode = AutoScaleMode.Dpi;
        ClientSize = new Size(486, 186);
        BackColor = Color.FromArgb(8, 18, 30);
        ForeColor = Color.FromArgb(238, 230, 215);
        StartPosition = FormStartPosition.CenterScreen;
        FormBorderStyle = FormBorderStyle.FixedSingle;
        MaximizeBox = false;
        Controls.Add(new Label {
            Text = "S O L V A N E", ForeColor = Color.FromArgb(233, 199, 139),
            Font = new Font("Georgia", 21), TextAlign = ContentAlignment.MiddleCenter,
            Bounds = new Rectangle(0, 20, 486, 52)
        });
        status.SetBounds(8, 84, 470, 32);
        status.TextAlign = ContentAlignment.MiddleCenter;
        progress.SetBounds(36, 132, 414, 14);
        Controls.Add(status);
        Controls.Add(progress);
        Shown += Start;
    }

    void Report(string message, int value)
    {
        BeginInvoke((Action)delegate { status.Text = message; progress.Value = value; });
    }

    async void Start(object sender, EventArgs args)
    {
        try
        {
            var install = new Install(home, Report, Install.Download);
            string dir;
            try { dir = await Task.Run(() => install.Update(Install.Verify)); }
            catch (Exception e)
            {
                dir = install.Current();
                if (dir == null) throw;
                if (MessageBox.Show(this, e.Message + "\n\nPlay the installed version?",
                                    "Solvane update unavailable", MessageBoxButtons.YesNo,
                                    MessageBoxIcon.Warning) != DialogResult.Yes) return;
            }
            status.Text = "Starting Solvane…";
            progress.Value = 100;
            var info = Install.Command(dir, "");
            info.RedirectStandardError = true;
            // Keep startup errors available even though players never see a terminal.
            var log = Path.Combine(home, "last-run.log");
            using (var output = File.Create(log))
            using (var game = Process.Start(info))
            {
                var copy = game.StandardError.BaseStream.CopyToAsync(output);
                Hide();
                await Task.Run(() => game.WaitForExit());
                await copy;
                if (game.ExitCode != 0)
                    throw new Exception("Solvane stopped (" + game.ExitCode + "). Details in " + log);
            }
        }
        catch (Exception e) { ShowError(e); }
        finally { Close(); }
    }
}
