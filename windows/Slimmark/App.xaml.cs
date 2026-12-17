using System.Windows;
using Slimmark.Core;

namespace Slimmark;

public partial class App : Application
{
    public static MainViewModel? Model { get; private set; }

    protected override async void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);
        var args = e.Args;
        var sharedDir = SharedFiles.Locate(AppContext.BaseDirectory);
        if (sharedDir == null)
        {
            MessageBox.Show("Slimmark's shared files are missing. Please download Slimmark again.", "Slimmark");
            Shutdown(1);
            return;
        }
        var shared = SharedFiles.Load(sharedDir);

        if (args.Length >= 2 && args[0] == "--self-test")
        {
            Shutdown(SelfTest.Run(shared, args[1]));
            return;
        }

        Model = new MainViewModel(shared, AppSettings.Load());
        var window = new MainWindow { DataContext = Model };
        window.Closed += (_, _) =>
        {
            Model.CleanUp();
            Shutdown();
        };
        window.Show();
        if (args.Length >= 3 && args[0] == "--screenshots")
        {
            Shutdown(await Screenshots.Run(Model, window, args[1], args[2]));
            return;
        }
        // Images opened with Slimmark from File Explorer.
        if (args.Length > 0) Model.Add(args);
    }
}
