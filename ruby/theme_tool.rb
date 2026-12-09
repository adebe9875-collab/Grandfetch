#!/usr/bin/env ruby
# Update the Grandfetch color without discarding other configuration settings.
require "fileutils"
require "tempfile"

THEMES = {
  "cyan" => "cyan", "forest" => "green", "sunset" => "yellow",
  "ocean" => "blue", "violet" => "magenta", "mono" => "white"
}.freeze

choice = ARGV[0]
unless ARGV.length == 1 && THEMES.key?(choice)
  warn "Usage: ruby theme_tool.rb THEME"
  warn "Themes: #{THEMES.keys.join(', ')}"
  exit 2
end

base = ENV["XDG_CONFIG_HOME"]
base = File.join(Dir.home, ".config") unless base && base.start_with?("/")
path = File.join(base, "grandfetch", "config.toml")
FileUtils.mkdir_p(File.dirname(path))
content = File.file?(path) ? File.read(path, encoding: "UTF-8") : ""
new_line = %(color = "#{THEMES.fetch(choice)}")

if content.match?(/^\s*color\s*=/)
  content.sub!(/^\s*color\s*=.*$/, new_line)
else
  content += "\n" unless content.empty? || content.end_with?("\n")
  content << new_line << "\n"
end

Tempfile.create(["grandfetch-config-", ".tmp"], File.dirname(path)) do |temp|
  temp.write(content)
  temp.flush
  temp.fsync
  File.rename(temp.path, path)
end
puts "Grandfetch theme set to #{choice}."
