"""core/settings.py: env inválida falha cedo com SystemExit e mensagem clara."""
from __future__ import annotations

import os

import pytest

from core import settings

_ENV_NAMES = (
    "REPODECK_ALLOW_REMOTE",
    "REPODECK_REMOTE_TOKEN",
    "REPODECK_PORT",
    "REPODECK_HOST",
    "REPODECK_LOG_FILE",
    "GHREPOSYNC_ALLOW_REMOTE",
    "ALLDOWN_ALLOW_REMOTE",
    "GHREPOSYNC_REMOTE_TOKEN",
    "ALLDOWN_REMOTE_TOKEN",
    "GHREPOSYNC_PORT",
    "REPOREFRESH_PORT",
    "ALLDOWN_PORT",
    "GHREPOSYNC_HOST",
    "ALLDOWN_HOST",
    "GHREPOSYNC_LOG_FILE",
    "ALLDOWN_LOG_FILE",
    "GITHUB_TOKEN",
)


@pytest.fixture(autouse=True)
def _clean_env(monkeypatch):
    for name in _ENV_NAMES:
        monkeypatch.delenv(name, raising=False)


def test_allow_remote_default_e_valores(monkeypatch):
    assert settings.allow_remote() is False
    monkeypatch.setenv("GHREPOSYNC_ALLOW_REMOTE", "1")
    assert settings.allow_remote() is True
    monkeypatch.setenv("GHREPOSYNC_ALLOW_REMOTE", "sim")
    with pytest.raises(SystemExit, match="GHREPOSYNC_ALLOW_REMOTE"):
        settings.allow_remote()


def test_allow_remote_aceita_variavel_legada(monkeypatch):
    monkeypatch.setenv("REPODECK_ALLOW_REMOTE", "1")
    assert settings.allow_remote() is True
    monkeypatch.setenv("ALLDOWN_ALLOW_REMOTE", "1")
    monkeypatch.delenv("REPODECK_ALLOW_REMOTE")
    assert settings.allow_remote() is True


def test_app_port(monkeypatch):
    assert settings.app_port() == 8000
    monkeypatch.setenv("REPODECK_PORT", "8123")
    assert settings.app_port() == 8123
    monkeypatch.delenv("REPODECK_PORT")
    monkeypatch.setenv("GHREPOSYNC_PORT", "8123")
    assert settings.app_port() == 8123
    monkeypatch.setenv("GHREPOSYNC_PORT", "abc")
    with pytest.raises(SystemExit, match="Porta inválida"):
        settings.app_port()
    monkeypatch.setenv("GHREPOSYNC_PORT", "80")
    with pytest.raises(SystemExit, match="1024-65535"):
        settings.app_port()


def test_app_port_aceita_variaveis_legadas(monkeypatch):
    monkeypatch.setenv("REPOREFRESH_PORT", "8123")
    assert settings.app_port() == 8123
    monkeypatch.delenv("REPOREFRESH_PORT")
    monkeypatch.setenv("ALLDOWN_PORT", "8124")
    assert settings.app_port() == 8124


def test_host_e_token_legados(monkeypatch):
    monkeypatch.setenv("ALLDOWN_HOST", "0.0.0.0")
    monkeypatch.setenv("ALLDOWN_REMOTE_TOKEN", "segredo-legado-1234")
    assert settings.host() == "0.0.0.0"
    assert settings.remote_token() == "segredo-legado-1234"


def test_validate_token_com_espacos_falha(monkeypatch):
    monkeypatch.setenv("GITHUB_TOKEN", "gh p_123")
    with pytest.raises(SystemExit, match="GITHUB_TOKEN"):
        settings.validate()


def test_log_file_default_none(monkeypatch, tmp_path):
    assert settings.log_file() is None
    monkeypatch.setenv("GHREPOSYNC_LOG_FILE", str(tmp_path / "sub" / "log.txt"))
    settings.validate()  # cria o diretório pai sem falhar
    assert (tmp_path / "sub").is_dir()


def test_write_env_lines_atomico_modo_0600_sem_tmp_orfao(monkeypatch, tmp_path):
    env = tmp_path / ".env"
    monkeypatch.setattr(settings, "_ENV_PATH", env)
    settings._write_env_lines(["B=2", "A=1"])
    assert env.read_text(encoding="utf-8") == "B=2\nA=1\n"
    if os.name != "nt":
        assert (env.stat().st_mode & 0o777) == 0o600
    assert list(tmp_path.glob(".env.tmp*")) == []


def test_write_env_falha_no_replace_preserva_antigo_e_limpa_tmp(monkeypatch, tmp_path):
    env = tmp_path / ".env"
    env.write_text("ANTIGO=1\n", encoding="utf-8")
    monkeypatch.setattr(settings, "_ENV_PATH", env)

    def falha_replace(_src, _dst):
        raise OSError("falha simulada no replace")

    monkeypatch.setattr(settings.os, "replace", falha_replace)
    with pytest.raises(OSError, match="falha simulada"):
        settings._write_env_lines(["NOVO=2"])
    assert env.read_text(encoding="utf-8") == "ANTIGO=1\n"
    assert list(tmp_path.glob(".env.tmp*")) == []
    assert not (tmp_path / ".env.tmp").exists()


def test_write_env_falha_no_fsync_preserva_antigo_e_limpa_tmp(monkeypatch, tmp_path):
    env = tmp_path / ".env"
    env.write_text("ANTIGO=1\n", encoding="utf-8")
    monkeypatch.setattr(settings, "_ENV_PATH", env)

    def falha_fsync(_fd):
        raise OSError("falha simulada no fsync")

    monkeypatch.setattr(settings.os, "fsync", falha_fsync)
    with pytest.raises(OSError, match="falha simulada"):
        settings._write_env_lines(["NOVO=2"])
    assert env.read_text(encoding="utf-8") == "ANTIGO=1\n"
    assert list(tmp_path.glob(".env.tmp*")) == []


def test_write_env_rejeita_symlink_no_destino(monkeypatch, tmp_path):
    alvo = tmp_path / "alvo.txt"
    alvo.write_text("ORIGINAL=1\n", encoding="utf-8")
    env = tmp_path / ".env"
    env.symlink_to(alvo)
    monkeypatch.setattr(settings, "_ENV_PATH", env)
    with pytest.raises(ValueError, match="symlink"):
        settings._write_env_lines(["NOVO=2"])
    assert alvo.read_text(encoding="utf-8") == "ORIGINAL=1\n"
    assert env.is_symlink()
    assert list(tmp_path.glob(".env.tmp*")) == []
