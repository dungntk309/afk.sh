class Afk < Formula
  desc "Keyboard-first idle party RPG for the terminal"
  homepage "https://github.com/dungntk309/afk.sh"
  stable do
    url "https://github.com/dungntk309/afk.sh/archive/refs/tags/v1.6.0.tar.gz"
    sha256 "266751ecff7f9ff2fbd6242f29d1feb4c9477b96d58d8d7ba7eb88a07585cc99"
    depends_on "python@3.13"
  end

  head do
    url "https://github.com/dungntk309/afk.sh.git", branch: "main"
    depends_on "rust" => :build
  end


  def install
    if build.head?
      %w[cli renderer].each do |crate|
        system "cargo", "build", "--release", "--locked", "--manifest-path", "#{crate}/Cargo.toml",
               "--target-dir", "target"
      end
      bin.install "target/release/afk", "target/release/afk-render"
      return
    end

    # The published v1.6.0 tarball predates the Rust crates.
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
    assert_match "AFK.sh", shell_output("#{bin}/afk --version")
    assert_match "Chúa Tể Rồng", shell_output("#{bin}/afk gallery")
  end
end
