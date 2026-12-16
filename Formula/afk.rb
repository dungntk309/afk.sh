class Afk < Formula
  desc "Keyboard-first idle party RPG for the terminal"
  homepage "https://github.com/dungntk309/afk.sh"
  url "https://github.com/dungntk309/afk.sh/archive/refs/tags/v1.2.2.tar.gz"
  sha256 "fdb936704145637680898124935332e60979d4cd5c64e893203c863bbf523493"
  head "https://github.com/dungntk309/afk.sh.git", branch: "main"

  depends_on "python@3.13"

  def install
    # Pure Python with no dependencies: ship the package and a small launcher.
    libexec.install "afk_sh"
    python = formula_opt_bin("python@3.13")/"python3.13"
    (bin/"afk").write <<~SH
      #!/bin/bash
      PYTHONPATH="#{libexec}" exec "#{python}" -m afk_sh "$@"
    SH
  end

  def caveats
    <<~EOS
      Saves live in ~/.afk-sh. Use a UTF-8 terminal; 100x32 or larger shows the large battle scene.
    EOS
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/afk --version")
    assert_match "Chúa Tể Rồng", shell_output("#{bin}/afk gallery")
  end
end
