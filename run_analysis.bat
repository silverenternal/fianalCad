@echo off
setlocal enabledelayedexpansion

REM 检查是否提供了参数
if "%~1"=="" (
    echo 使用方法: %0 ^<DXF文件路径^> [选项]
    echo.
    echo 选项:
    echo   --no-visualize  不生成可视化图像
    echo   -o ^<输出路径^>   指定输出图像路径
    echo.
    echo 示例:
    echo   %0 dxfs/报告厅1.dxf
    echo   %0 dxfs/报告厅1.dxf --no-visualize
    echo   %0 dxfs/报告厅1.dxf -o output/custom_image.png
    echo.
    goto :end
)

REM 构建cargo run命令
set "cmd=cargo run --release -- "
for %%a in (%*) do (
    set "arg=%%a"
    REM 检查参数是否包含空格，如果是则加引号
    if "!arg!" neq "!arg: =!" (
        set "cmd=!cmd!'!arg!' "
    ) else (
        set "cmd=!cmd!!arg! "
    )
)

echo 正在运行: !cmd!
echo.
call !cmd!

:end