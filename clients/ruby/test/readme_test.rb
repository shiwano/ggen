# frozen_string_literal: true

require_relative "test_helper"

class ReadmeTest < Minitest::Test
  def test_the_ruby_examples_of_the_readmes_parse
    %w[README.md clients/ruby/README.md].each do |readme|
      blocks = File.read(File.join(Support::ROOT, readme)).scan(/^```ruby\n(.*?)^```$/m).map(&:first)
      refute_empty blocks, readme
      blocks.each { |block| RubyVM::InstructionSequence.compile(block) }
    end
  end
end
