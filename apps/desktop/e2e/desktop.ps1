# Órdenes por la entrada estándar: el atajo Ctrl+Alt+Shift+F11, qué ventana tiene
# el foco, y otro programa que ocupa un atajo o quita el foco.
Add-Type @"
using System;using System.Text;using System.Runtime.InteropServices;
public class K{
[DllImport("user32.dll")]public static extern bool SetForegroundWindow(IntPtr h);
[DllImport("user32.dll")]public static extern void keybd_event(byte v,byte s,uint f,UIntPtr e);
[DllImport("user32.dll")]public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")]public static extern int GetWindowThreadProcessId(IntPtr h,out int p);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern int GetWindowText(IntPtr h,StringBuilder b,int n);
[DllImport("user32.dll")]public static extern bool RegisterHotKey(IntPtr h,int i,uint m,uint v);
[DllImport("user32.dll")]public static extern bool UnregisterHotKey(IntPtr h,int i);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern IntPtr FindWindowEx(IntPtr a,IntPtr b,string c,string t);
[DllImport("user32.dll")]static extern bool PostMessage(IntPtr h,uint m,IntPtr w,IntPtr l);
public static bool Leave(int pid,uint m,int w){IntPtr h=IntPtr.Zero;while((h=FindWindowEx(IntPtr.Zero,h,"CoffretSessionEvents",null))!=IntPtr.Zero){int p;GetWindowThreadProcessId(h,out p);if(p==pid)return PostMessage(h,m,(IntPtr)w,IntPtr.Zero);}return false;}}
"@
Add-Type -AssemblyName System.Windows.Forms
function Shortcut{foreach($k in 0x11,0x12,0x10,0x7A){[K]::keybd_event($k,0,0,[UIntPtr]::Zero)};foreach($k in 0x7A,0x10,0x12,0x11){[K]::keybd_event($k,0,2,[UIntPtr]::Zero)}}
$form=$null
while($null -ne ($c=[Console]::In.ReadLine())){switch -regex ($c){
 '^(win-l|win-back|suspend) (\d+)$'{$m=@{'win-l'=(0x2B1,7);'win-back'=(0x2B1,8);'suspend'=(0x218,4)}[$Matches[1]];[string][K]::Leave([int]$Matches[2],$m[0],$m[1])}
 '^shortcut$'{Shortcut;Start-Sleep -Milliseconds 120;'ok'}
 '^front$'{$h=[K]::GetForegroundWindow();$b=New-Object Text.StringBuilder 200;[void][K]::GetWindowText($h,$b,200);$p=0;[void][K]::GetWindowThreadProcessId($h,[ref]$p);"$h $b pid=$p"}
 '^take$'{[string][K]::RegisterHotKey([IntPtr]::Zero,7,7,0x79)}
 '^drop$'{[string][K]::UnregisterHotKey([IntPtr]::Zero,7)}
 '^steal-focus$'{$form=New-Object Windows.Forms.Form;$form.Text='prueba';$form.Size='200,100';$form.TopMost=$true;$form.Show();$form.Activate();[Windows.Forms.Application]::DoEvents();Start-Sleep -Milliseconds 300;[Windows.Forms.Application]::DoEvents();$form.Close();'ok'}
 default{'ok'}}}
