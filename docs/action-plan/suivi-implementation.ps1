if (-not ('SuiviPhotoFinder' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Diagnostics;
using System.IO;
using System.Threading;

public sealed class SuiviPhotoFinder : IDisposable
{
    private readonly object gate = new object();
    private readonly Stopwatch elapsed;
    private readonly Timer timer;
    private string phase;
    private bool disposed;

    public SuiviPhotoFinder(string phaseInitiale, TimeSpan intervalle, Stopwatch chronometre)
    {
        elapsed = chronometre;
        phase = phaseInitiale;
        Ecrire(phase);
        timer = new Timer(PublierPointMinute, null, intervalle, intervalle);
    }

    public void Publier(string message)
    {
        lock (gate)
        {
            if (disposed) return;
            phase = message;
            Ecrire(phase);
        }
    }

    private void PublierPointMinute(object state)
    {
        lock (gate)
        {
            if (disposed) return;
            Ecrire("Point de progression — " + phase);
        }
    }

    private void Ecrire(string message)
    {
        try
        {
            Console.WriteLine("[Total écoulé {0:c}] {1}", elapsed.Elapsed, message);
        }
        catch (IOException)
        {
            // Le flux de sortie peut disparaître si le terminal ferme.
        }
    }

    public void Dispose()
    {
        lock (gate)
        {
            disposed = true;
            timer.Dispose();
        }
    }
}
'@
}
