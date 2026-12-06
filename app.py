from packaging.version import Version

def supported(version):
    return Version(version) >= Version('1.0')
