import os
import glob
import fdt

ROOT_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
dtb_files = sorted(glob.glob(os.path.join(ROOT_DIR, 'stock', 'dtbs', '*E2M*.dtb')))
print(f"Found {len(dtb_files)} E2M DTB files.")

for dtb_path in dtb_files:
    filename = os.path.basename(dtb_path)
    print("=" * 60)
    print(f"File: {filename}")
    try:
        with open(dtb_path, 'rb') as f:
            dtb_data = f.read()
        obj = fdt.parse_dtb(dtb_data)
        
        # Root properties
        root = obj.root
        for prop in ['model', 'compatible', 'qcom,msm-id', 'qcom,board-id', 'qcom,pmic-id']:
            if root.exist_property(prop):
                val = root.get_property(prop).value
                print(f"  {prop}: {val}")
    except Exception as e:
        print(f"  Error reading {filename}: {e}")
