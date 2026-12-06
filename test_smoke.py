from app import supported

def test_smoke():
    assert supported('2.0')
    assert not supported('0.9')
