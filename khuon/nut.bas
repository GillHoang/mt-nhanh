Attribute VB_Name = "MTNhanh" ' NOSONAR
Option Explicit
#If VBA7 Then
Private Declare PtrSafe Sub Sleep Lib "kernel32" (ByVal ms As Long)
#Else
Private Declare Sub Sleep Lib "kernel32" (ByVal ms As Long)
#End If
Private dangChay As Boolean

' Word nap thanh nut (onLoad): chay ngam phan go chu Viet thang vao cua so MathType, no tu tat khi Word dong.
' Khong dung AutoExec: file nut tu dung khong co vbaData.xml nen Word khong tu goi
Public Sub MTNhanh_Nap(ribbon As Object)
    On Error Resume Next
    If CreateObject("Scripting.FileSystemObject").FileExists(EXE()) Then CreateObject("WScript.Shell").Run """" & EXE() & """ --go-viet", 0, False
End Sub

Public Sub MTNhanh_Bam(control As Object)
    MTNhanh_Chay
End Sub

Public Sub MTNhanh_Theo(control As Object)
    MTNhanh_TheoChu
End Sub

Public Sub MTNhanh_Form(control As Object)
    Lam " --format " & control.Tag
End Sub

Public Sub MTNhanh_Format()
    Lam " --format"
End Sub

Public Sub MTNhanh_DanhDauNguon(control As Object)
    MTNhanh_Nguon
End Sub

Public Sub MTNhanh_Nguon()
    Lam " --nguon"
End Sub

Public Sub MTNhanh_Chay()
    Lam ""
End Sub

Public Sub MTNhanh_TheoChu()
    Lam " --theo"
End Sub

Private Sub Lam(them As String)
    Dim d As Document, f As String, l As String, vt As Double, tl As Long, kieu As Long, m As Document, tg As Double, ma As Long
    If dangChay Then Exit Sub
    If Documents.Count = 0 Then Bao "Chưa mở file nào.": Exit Sub
    On Error Resume Next
    Set d = ActiveDocument
    On Error GoTo 0
    If d Is Nothing Then Bao "File đang ở chế độ Protected View. Hãy bấm Enable Editing trước.": Exit Sub
    If d.Path = "" Then Bao "Hãy lưu file này thành .docx trước rồi bấm lại.": Exit Sub
    f = d.FullName
    If LCase$(Right$(f, 5)) <> ".docx" Then Bao "Chỉ sửa được file .docx. Hãy lưu lại thành .docx rồi bấm lại.": Exit Sub
    If InStr(f, "://") > 0 Then Bao "File đang nằm trên OneDrive/SharePoint. Hãy lưu một bản về máy rồi bấm lại.": Exit Sub
    If d.ReadOnly Then Bao "File đang mở ở chế độ chỉ đọc nên không sửa được.": Exit Sub
    If Not CreateObject("Scripting.FileSystemObject").FileExists(EXE()) Then Bao "Không tìm thấy TDE Tools. Hãy cài lại.": Exit Sub
    dangChay = True: ma = 2
    ' hoi ten nguon truoc, thoi thi khong dong file
    If them = " --nguon" Then
        On Error GoTo LoiLuu
        If Not d.Saved Then d.Save
        If Not d.Saved Then GoTo Xong
        On Error GoTo LoiHoi
        If ChoXong("--hoi-nguon """ & f & """") <> 0 Then GoTo Xong
    End If
    tg = Timer
    On Error GoTo LoiLuu
    If Not d.Saved Then d.Save
    If Not d.Saved Then GoTo Xong
    If d.Content.End > 0 Then vt = Selection.Start / d.Content.End
    tl = 100: kieu = wdPrintView
    On Error Resume Next
    tl = ActiveWindow.View.Zoom.Percentage: kieu = ActiveWindow.View.Type
    Err.Clear
    On Error GoTo LoiLuu
    d.Close wdDoNotSaveChanges
    Set d = Nothing
    On Error GoTo LoiChay
    ma = ChoXong("--word """ & f & """" & them & " --sau")
MoLai:
    On Error GoTo LoiMo
    Application.ScreenUpdating = False
    Set m = Documents.Open(FileName:=f, AddToRecentFiles:=True)
    On Error Resume Next
    If ActiveWindow.View.Type <> kieu Then ActiveWindow.View.Type = kieu
    If ActiveWindow.View.Zoom.Percentage <> tl Then ActiveWindow.View.Zoom.Percentage = tl
    m.Range(CLng(vt * m.Content.End), CLng(vt * m.Content.End)).Select
    m.Saved = True
    Application.ScreenUpdating = True
    Application.Activate
    ' file da mo lai: bao thoi gian that tu luc bam, so cong thuc, so ky tu
    If ma = 0 Or ma = 1 Then
        tg = Timer - tg
        If tg < 0 Then tg = tg + 86400
        CreateObject("WScript.Shell").Run """" & EXE() & """ --ket-qua " & CLng(tg * 10), 1, False
    End If
Xong:
    dangChay = False
    Exit Sub
LoiHoi:
    l = Err.Description: dangChay = False
    Bao "Không chạy được TDE Tools, file chưa sửa." & vbCr & l
    Exit Sub
LoiLuu:
    l = Err.Description: dangChay = False
    Bao "Không lưu hoặc đóng được file nên chưa sửa gì." & vbCr & l
    Exit Sub
LoiChay:
    l = Err.Description
    Bao "Không chạy được TDE Tools, file chưa sửa." & vbCr & l
    Resume MoLai
LoiMo:
    l = Err.Description: dangChay = False
    Application.ScreenUpdating = True
    Bao "Không mở lại được file, hãy mở bằng tay:" & vbCr & f & vbCr & l
End Sub

Private Function ChoXong(lenh As String) As Long
    Dim p As Object
    Set p = CreateObject("WScript.Shell").Exec("""" & EXE() & """ " & lenh)
    Do While p.Status = 0
        DoEvents
        Sleep 40
    Loop
    ChoXong = p.ExitCode
End Function

Private Sub Bao(s As String)
    CreateObject("WScript.Shell").Popup s, 0, "TDE Tools", 48
End Sub

Private Function EXE() As String
    EXE = "@EXE@"
End Function

' |XXXX la ma ky tu; dau | khong bao gio co trong ten file
Private Function U(s As String) As String
    Dim i As Long
    i = InStr(s, "|")
    Do While i > 0
        s = Left$(s, i - 1) & ChrW$(CLng("&H" & Mid$(s, i + 1, 4))) & Mid$(s, i + 5)
        i = InStr(i + 1, s, "|")
    Loop
    U = s
End Function
