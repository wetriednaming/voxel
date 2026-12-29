import pytest
from progresso import calcular_progresso


def test_so_chega_a_100_quando_tudo_foi_visto():
    assert calcular_progresso(199, 200) == 99
    assert calcular_progresso(200, 200) == 100


def test_total_zerado_diz_o_que_corrigir():
    with pytest.raises(ValueError, match="maior que zero"):
        calcular_progresso(0, 0)


def test_mais_vistos_do_que_o_total_nao_passa():
    with pytest.raises(ValueError, match="13 de 12"):
        calcular_progresso(13, 12)
