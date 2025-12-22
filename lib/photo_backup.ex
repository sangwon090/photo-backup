defmodule PhotoBackup.CLI do
  def read_config(filename \\ "Config.toml") do
    filename
      |> File.read!()
      |> Toml.decode!()
  end

  def copy_file(filename, src_dir, dst_dir) do
    src_path = Path.join(src_dir, filename)
    dst_path = Path.join(dst_dir, filename)

    if File.exists?(dst_path) do
      {:exists, filename}
    else
      File.copy!(src_path, dst_path)
      {:success, filename}
    end
  end

  def log_status({status, filename}, count, index) do
    case status do
      :success ->
        IO.puts("[#{index+1}/#{count}] `#{filename}` copied successfully.")
      :exists ->
        IO.puts("[#{index+1}/#{count}] `#{filename}` already exists.")
    end
  end

  def main(_) do
    %{ "src_dir" => src_dir, "dst_dir" => dst_dir } = read_config()

    files = File.ls!(src_dir)
    count = length(files)

    files
      |> Enum.with_index()
      |> Enum.each(fn {filename, index} ->
        filename
          |> copy_file(src_dir, dst_dir)
          |> log_status(count, index)
        end)
  end
end
