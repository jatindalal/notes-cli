vim.keymap.set("n", "<leader>bb", function()
    vim.cmd.split()
    vim.cmd.terminal("cd frontend && DYLD_LIBRARY_PATH=../build cargo run")
end)
