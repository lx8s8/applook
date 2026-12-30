using System;
using System.Collections.Generic;
using System.IO;
using System.Windows;

namespace AppLook.App
{
    public partial class App : Application
    {
        protected override void OnStartup(StartupEventArgs e)
        {
            base.OnStartup(e);

            DispatcherUnhandledException += (_, args) =>
            {
                try
                {
                    MessageBox.Show(
                        args.Exception.Message,
                        "AppLook",
                        MessageBoxButton.OK,
                        MessageBoxImage.Error);
                }
                catch { }
                args.Handled = true;
            };

            var paths = new List<string>();
            if (e.Args != null)
            {
                foreach (var raw in e.Args)
                {
                    if (string.IsNullOrWhiteSpace(raw))
                        continue;
                    if (string.Equals(raw, "--diff", StringComparison.OrdinalIgnoreCase) ||
                        string.Equals(raw, "-d", StringComparison.OrdinalIgnoreCase))
                        continue;
                    if (File.Exists(raw) || Directory.Exists(raw))
                        paths.Add(Path.GetFullPath(raw));
                }
            }

            var win = new MainWindow(paths);
            MainWindow = win;
            win.Show();
        }
    }
}
