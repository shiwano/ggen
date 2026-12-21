# frozen_string_literal: true

require_relative "lib/ggen/version"

Gem::Specification.new do |spec|
  spec.name = "ggen"
  spec.version = GGen::VERSION
  spec.authors = ["shiwano"]
  spec.summary = "Run image, video, and audio models with ggen from Ruby"
  spec.homepage = "https://github.com/shiwano/ggen"
  spec.license = "MIT"
  spec.required_ruby_version = ">= 3.3"
  spec.files = Dir["lib/**/*.rb", "sig/**/*.rbs"] +
               %w[README.md LICENSE].select { |f| File.exist?(File.join(__dir__, f)) }
  spec.metadata = { "source_code_uri" => "https://github.com/shiwano/ggen/tree/main/clients/ruby",
                    "rubygems_mfa_required" => "true" }
end
