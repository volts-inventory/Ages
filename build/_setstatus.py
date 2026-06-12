import json,sys
path='build/BACKLOG.json'
tid,new=sys.argv[1],sys.argv[2]
d=json.load(open(path))
def walk(o):
    if isinstance(o,dict):
        if o.get('id')==tid and 'status' in o: o['status']=new; return True
        return any(walk(v) for v in o.values())
    if isinstance(o,list): return any(walk(v) for v in o)
    return False
ok=walk(d)
json.dump(d,open(path,'w'),indent=2)
print(f"{tid} -> {new} : {'OK' if ok else 'NOT FOUND'}")
