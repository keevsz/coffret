# Una ventana cualquiera, para ver si el foco vuelve a ella. Se cierra sola al minuto.
Add-Type -A System.Windows.Forms
Add-Type 'using System;using System.Runtime.InteropServices;public class O{[DllImport("user32.dll")]public static extern bool SetForegroundWindow(IntPtr h);[DllImport("user32.dll")]public static extern void keybd_event(byte v,byte s,uint f,UIntPtr e);}'
$f=New-Object Windows.Forms.Form; $f.Text='otro programa'; $f.Size='320,140'
$f.Add_Shown({[O]::keybd_event(0x12,0,0,[UIntPtr]::Zero);[void][O]::SetForegroundWindow($f.Handle);[O]::keybd_event(0x12,0,2,[UIntPtr]::Zero)})
$t=New-Object Windows.Forms.Timer; $t.Interval=60000; $t.Add_Tick({$f.Close()}); $t.Start(); [void]$f.ShowDialog()
